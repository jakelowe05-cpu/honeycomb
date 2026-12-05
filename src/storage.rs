use anyhow::{bail, Context, Result};
use fs2::available_space;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use walkdir::WalkDir;

const RESERVATIONS_FILE: &str = ".honeycomb-storage-reservations.json";
const MIN_FREE_HEADROOM: u64 = 1024 * 1024 * 1024;
const REPLICA_PREFIX: &str = "Honeycomb-replica-";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StorageReservation {
    pub peer_device_id: String,
    pub reserved_bytes: u64,
    pub destination: String,
    pub updated_unix: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ReservationFile {
    version: u32,
    reservations: Vec<StorageReservation>,
}

fn reservation_path(root: &Path) -> PathBuf {
    root.join(RESERVATIONS_FILE)
}

fn read_reservations(root: &Path) -> Result<ReservationFile> {
    let path = reservation_path(root);
    if !path.exists() {
        return Ok(ReservationFile { version: 1, reservations: Vec::new() });
    }
    let bytes = fs::read(&path).with_context(|| format!("Could not read {}", path.display()))?;
    let file: ReservationFile = serde_json::from_slice(&bytes)
        .context("Storage reservation file is invalid")?;
    if file.version != 1 {
        bail!("This storage reservation file uses an unsupported version.");
    }
    Ok(file)
}

fn write_reservations(root: &Path, file: &ReservationFile) -> Result<()> {
    let target = reservation_path(root);
    let temp = root.join(".honeycomb-storage-reservations.tmp");
    let bytes = serde_json::to_vec_pretty(file)?;
    let mut output = OpenOptions::new().write(true).create(true).truncate(true).open(&temp)?;
    output.write_all(&bytes)?;
    output.sync_all()?;
    fs::rename(&temp, &target).context("Could not safely save storage reservations")?;
    Ok(())
}

fn validate_peer_id(peer_id: &str) -> Result<()> {
    if peer_id.len() != 32 || !peer_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("The trusted device ID is invalid.");
    }
    Ok(())
}

/// Counts the existing on-disk replica data for one peer. Symlinks are never followed.
fn existing_replica_bytes(root: &Path, peer_id: &str) -> Result<u64> {
    validate_peer_id(peer_id)?;
    let prefix = format!("{REPLICA_PREFIX}{}-", peer_id.to_ascii_lowercase());
    let mut total = 0u64;

    for item in fs::read_dir(root).with_context(|| format!("Could not scan storage folder {}", root.display()))? {
        let item = item?;
        let file_type = item.file_type()?;
        if !file_type.is_dir() || !item.file_name().to_string_lossy().starts_with(&prefix) {
            continue;
        }

        for entry in WalkDir::new(item.path()).follow_links(false) {
            let entry = entry?;
            if entry.file_type().is_file() {
                total = total.checked_add(entry.metadata()?.len())
                    .context("Existing replica size overflow")?;
            }
        }
    }
    Ok(total)
}

/// Creates or updates a per-friend logical quota on a selected local drive.
/// This does not preallocate disk blocks; every write must still check real free space.
pub fn configure(root: &Path, peer_id: &str, reserved_bytes: u64) -> Result<StorageReservation> {
    validate_peer_id(peer_id)?;
    if reserved_bytes == 0 { bail!("Choose a storage allocation greater than zero."); }
    fs::create_dir_all(root).with_context(|| format!("Could not create storage folder {}", root.display()))?;
    let root = fs::canonicalize(root)?;
    let mut file = read_reservations(&root)?;
    let other_allocations = file.reservations.iter()
        .filter(|item| !item.peer_device_id.eq_ignore_ascii_case(peer_id))
        .try_fold(0u64, |sum, item| sum.checked_add(item.reserved_bytes))
        .context("Total friend storage allocations overflow")?;
    let available = available_space(&root)?;
    let required = reserved_bytes.checked_add(other_allocations)
        .and_then(|n| n.checked_add(MIN_FREE_HEADROOM))
        .context("Requested storage allocation is too large")?;
    if available < required {
        bail!("Not enough free space. This allocation needs {}, including other friends' allocations and 1 GiB of safety headroom; this drive has {} free.", required, available);
    }
    let reservation = StorageReservation {
        peer_device_id: peer_id.to_ascii_lowercase(),
        reserved_bytes,
        destination: root.to_string_lossy().into_owned(),
        updated_unix: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
    };
    file.reservations.retain(|item| !item.peer_device_id.eq_ignore_ascii_case(peer_id));
    file.reservations.push(reservation.clone());
    write_reservations(&root, &file)?;
    Ok(reservation)
}

/// Checks the cumulative per-friend quota and actual free disk space before accepting bytes.
/// Repeated transfers cannot silently exceed the friend's configured allocation.\n/// Existing replicas are measured from disk, so stale quota metadata cannot grant extra space.
pub fn check_incoming(root: &Path, peer_id: &str, incoming_bytes: u64) -> Result<StorageReservation> {
    validate_peer_id(peer_id)?;
    let root = fs::canonicalize(root).context("The reserved storage folder is unavailable")?;
    let file = read_reservations(&root)?;
    let reservation = file.reservations.iter()
        .find(|item| item.peer_device_id.eq_ignore_ascii_case(peer_id))
        .cloned()
        .context("No storage allocation exists for this friend. Set up their storage before receiving a backup.")?;

    let already_stored = existing_replica_bytes(&root, peer_id)?;
    let projected = already_stored.checked_add(incoming_bytes)
        .context("Projected peer storage usage overflow")?;
    if projected > reservation.reserved_bytes {
        bail!("This friend has already used {}. The new backup would bring their total to {}, but their allocation is only {}. Increase the allocation or remove an older replica first.",
            already_stored, projected, reservation.reserved_bytes);
    }

    let available = available_space(&root)?;
    if available < incoming_bytes.saturating_add(MIN_FREE_HEADROOM) {
        bail!("The destination drive no longer has enough free space. Free up space or choose another drive before receiving this backup.");
    }
    Ok(reservation)
}

pub fn list(root: &Path) -> Result<Vec<StorageReservation>> {
    let root = fs::canonicalize(root)?;
    Ok(read_reservations(&root)?.reservations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_malformed_device_ids() {
        assert!(validate_peer_id("not-a-device-id").is_err());
        assert!(validate_peer_id("0123456789abcdef0123456789abcdef").is_ok());
    }

    #[test]
    fn reservation_file_round_trips() {
        let root = std::env::temp_dir().join(format!("honeycomb-storage-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let mut file = ReservationFile { version: 1, reservations: vec![] };
        file.reservations.push(StorageReservation {
            peer_device_id: "0123456789abcdef0123456789abcdef".into(),
            reserved_bytes: 1024,
            destination: root.to_string_lossy().into_owned(),
            updated_unix: 1,
        });
        write_reservations(&root, &file).unwrap();
        assert_eq!(read_reservations(&root).unwrap().reservations, file.reservations);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn counts_existing_replicas_only_for_the_matching_peer() {
        let root = std::env::temp_dir().join(format!("honeycomb-replica-usage-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let peer = "0123456789abcdef0123456789abcdef";
        let other = "abcdef0123456789abcdef0123456789";
        let replica = root.join(format!("{REPLICA_PREFIX}{peer}-123"));
        let other_replica = root.join(format!("{REPLICA_PREFIX}{other}-456"));
        fs::create_dir_all(replica.join("snapshots")).unwrap();
        fs::create_dir_all(&other_replica).unwrap();
        fs::write(replica.join("snapshots").join("one.hny"), vec![0u8; 123]).unwrap();
        fs::write(other_replica.join("two.hny"), vec![0u8; 456]).unwrap();

        assert_eq!(existing_replica_bytes(&root, peer).unwrap(), 123);
        assert_eq!(existing_replica_bytes(&root, other).unwrap(), 456);
        let _ = fs::remove_dir_all(root);
    }
}
