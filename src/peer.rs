use anyhow::{bail, Context, Result};
use ed25519_dalek::{Signature, VerifyingKey, Verifier};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use snow::{Builder, TransportState};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Component, Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use walkdir::WalkDir;

const MANIFEST: &str = "manifest.hny";
const MANIFEST_BACKUP: &str = ".manifest-backup.hny";
const NOISE_PATTERN: &str = "Noise_NN_25519_ChaChaPoly_BLAKE2s";
const MAX_FRAME: usize = 64 * 1024;
const CHUNK_SIZE: usize = 48 * 1024;
const MAX_FILES: u32 = 100_000;
const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024 + 64;
const MAX_TOTAL_BYTES: u64 = 20 * 1024 * 1024 * 1024;
const TRANSFER_CONTEXT: &[u8] = b"HONEYCOMB-REPLICA-SESSION-V1";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PeerHello { device_id: String, public_key: String, signature: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
struct FileMeta { path: String, size: u64, sha256: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
struct BundleHeader { file_count: u32, total_bytes: u64 }
#[derive(Debug, Clone, Serialize, Deserialize)]
struct TransferReceipt { ok: bool, message: String }

struct SourceFile { path: String, full_path: PathBuf, size: u64, sha256: String }

fn send_frame(stream: &mut TcpStream, bytes: &[u8]) -> Result<()> {
    if bytes.is_empty() || bytes.len() > MAX_FRAME { bail!("Network frame has an invalid size."); }
    stream.write_all(&(bytes.len() as u32).to_be_bytes())?;
    stream.write_all(bytes)?;
    stream.flush()?;
    Ok(())
}

fn receive_frame(stream: &mut TcpStream) -> Result<Vec<u8>> {
    let mut length = [0u8; 4];
    stream.read_exact(&mut length).context("Connection ended before a frame header arrived")?;
    let length = u32::from_be_bytes(length) as usize;
    if length == 0 || length > MAX_FRAME { bail!("Incoming network frame has an invalid size."); }
    let mut bytes = vec![0u8; length];
    stream.read_exact(&mut bytes).context("Connection ended during a network frame")?;
    Ok(bytes)
}

fn send_secure(transport: &mut TransportState, stream: &mut TcpStream, plaintext: &[u8]) -> Result<()> {
    let mut ciphertext = vec![0u8; MAX_FRAME];
    let length = transport.write_message(plaintext, &mut ciphertext)
        .context("Could not encrypt a peer-transfer message")?;
    send_frame(stream, &ciphertext[..length])
}

fn receive_secure(transport: &mut TransportState, stream: &mut TcpStream) -> Result<Vec<u8>> {
    let ciphertext = receive_frame(stream)?;
    let mut plaintext = vec![0u8; MAX_FRAME];
    let length = transport.read_message(&ciphertext, &mut plaintext)
        .context("Peer-transfer authentication failed")?;
    plaintext.truncate(length);
    Ok(plaintext)
}

fn signed_hello(identity: &crate::identity::DeviceIdentity, handshake_hash: &[u8]) -> Result<Vec<u8>> {
    let mut signed = Vec::with_capacity(TRANSFER_CONTEXT.len() + handshake_hash.len());
    signed.extend_from_slice(TRANSFER_CONTEXT);
    signed.extend_from_slice(handshake_hash);
    let hello = PeerHello {
        device_id: identity.info.device_id.clone(),
        public_key: identity.info.public_key.clone(),
        signature: hex::encode(identity.sign(&signed)),
    };
    Ok(serde_json::to_vec(&hello)?)
}

fn verify_hello(bytes: &[u8], handshake_hash: &[u8]) -> Result<PeerHello> {
    let hello: PeerHello = serde_json::from_slice(bytes).context("Peer sent an invalid identity message")?;
    let public_bytes = hex::decode(&hello.public_key).context("Peer public key is not valid hex")?;
    let public_array: [u8; 32] = public_bytes.try_into()
        .map_err(|_| anyhow::anyhow!("Peer public key must be 32 bytes"))?;
    let key = VerifyingKey::from_bytes(&public_array).context("Peer public key is invalid")?;
    let digest = Sha256::digest(public_array);
    let expected_id = hex::encode(&digest[..16]);
    if hello.device_id != expected_id { bail!("Peer device ID does not match its public key."); }
    let signature_bytes = hex::decode(&hello.signature).context("Peer signature is not valid hex")?;
    let signature = Signature::from_slice(&signature_bytes).context("Peer signature is invalid")?;
    let mut signed = Vec::with_capacity(TRANSFER_CONTEXT.len() + handshake_hash.len());
    signed.extend_from_slice(TRANSFER_CONTEXT);
    signed.extend_from_slice(handshake_hash);
    key.verify(&signed, &signature).context("Peer identity signature verification failed")?;
    Ok(hello)
}

fn trusted_peer(device_id: &str) -> Result<crate::pairing::PeerInfo> {
    crate::pairing::list_peers()?
        .into_iter()
        .find(|peer| peer.device_id == device_id)
        .context("That device is not in your trusted-device list. Pair with it first.")
}

fn verify_trusted_identity(hello: &PeerHello) -> Result<()> {
    let trusted = trusted_peer(&hello.device_id)?;
    if trusted.public_key != hello.public_key {
        bail!("The peer's public key does not match the key saved during pairing.");
    }
    Ok(())
}

fn initiator_session(stream: &mut TcpStream, identity: &crate::identity::DeviceIdentity, expected_peer_id: &str) -> Result<TransportState> {
    let pattern = NOISE_PATTERN.parse().context("Invalid Noise protocol configuration")?;
    let mut noise = Builder::new(pattern).build_initiator()?;
    let mut message = vec![0u8; MAX_FRAME];
    let length = noise.write_message(&[], &mut message)?;
    send_frame(stream, &message[..length])?;
    let incoming = receive_frame(stream)?;
    let mut payload = vec![0u8; MAX_FRAME];
    noise.read_message(&incoming, &mut payload)?;
    if !noise.is_handshake_finished() { bail!("Secure connection handshake did not finish."); }
    let handshake_hash = noise.get_handshake_hash().to_vec();
    let mut transport = noise.into_transport_mode()?;

    send_secure(&mut transport, stream, &signed_hello(identity, &handshake_hash)?)?;
    let remote_hello = receive_secure(&mut transport, stream)?;
    let peer = verify_hello(&remote_hello, &handshake_hash)?;
    verify_trusted_identity(&peer)?;
    if peer.device_id != expected_peer_id { bail!("The connected device is not the trusted device you selected."); }
    Ok(transport)
}

fn responder_session(stream: &mut TcpStream, identity: &crate::identity::DeviceIdentity) -> Result<(TransportState, PeerHello)> {
    let pattern = NOISE_PATTERN.parse().context("Invalid Noise protocol configuration")?;
    let mut noise = Builder::new(pattern).build_responder()?;
    let incoming = receive_frame(stream)?;
    let mut payload = vec![0u8; MAX_FRAME];
    noise.read_message(&incoming, &mut payload)?;
    let mut message = vec![0u8; MAX_FRAME];
    let length = noise.write_message(&[], &mut message)?;
    send_frame(stream, &message[..length])?;
    if !noise.is_handshake_finished() { bail!("Secure connection handshake did not finish."); }
    let handshake_hash = noise.get_handshake_hash().to_vec();
    let mut transport = noise.into_transport_mode()?;

    let remote_hello = receive_secure(&mut transport, stream)?;
    let peer = verify_hello(&remote_hello, &handshake_hash)?;
    verify_trusted_identity(&peer)?;
    send_secure(&mut transport, stream, &signed_hello(identity, &handshake_hash)?)?;
    Ok((transport, peer))
}

fn valid_repo_relative(value: &str) -> Result<PathBuf> {
    let path = Path::new(value);
    if path.as_os_str().is_empty() || path.is_absolute()
        || path.components().any(|component| !matches!(component, Component::Normal(_)))
    {
        bail!("Backup contains an unsafe relative path.");
    }
    let first = path.components().next();
    let allowed = first == Some(Component::Normal("snapshots".as_ref()))
        || value == MANIFEST || value == MANIFEST_BACKUP;
    if !allowed { bail!("The selected folder is not a Honeycomb backup repository."); }
    Ok(path.to_path_buf())
}

fn hash_file(path: &Path) -> Result<(u64, String)> {
    let mut file = File::open(path).with_context(|| format!("Cannot open {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut size = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 { break; }
        size = size.checked_add(read as u64).context("File size overflow")?;
        hasher.update(&buffer[..read]);
    }
    Ok((size, hex::encode(hasher.finalize())))
}

fn collect_repository_files(repository: &Path) -> Result<Vec<SourceFile>> {
    if !repository.is_dir() { bail!("Choose an existing Honeycomb backup repository."); }
    let root = fs::canonicalize(repository)?;
    let mut files = Vec::new();
    let mut total = 0u64;
    for entry in WalkDir::new(&root).follow_links(false) {
        let entry = entry.with_context(|| format!("Could not scan {}", root.display()))?;
        if entry.file_type().is_symlink() || !entry.file_type().is_file() { continue; }
        let relative = entry.path().strip_prefix(&root)?;
        let value = relative.to_str().context("Backup contains a filename that cannot be represented safely")?
            .replace('\\', "/");
        let safe = match valid_repo_relative(&value) { Ok(path) => path, Err(_) => continue };
        let (size, sha256) = hash_file(entry.path())?;
        if size > MAX_FILE_BYTES { bail!("A backup repository file exceeds the transfer limit: {value}"); }
        total = total.checked_add(size).context("Backup repository size overflow")?;
        if total > MAX_TOTAL_BYTES { bail!("This preview limits one peer backup transfer to 20 GiB."); }
        files.push(SourceFile { path: safe.to_string_lossy().replace('\\', "/"), full_path: entry.path().to_path_buf(), size, sha256 });
        if files.len() > MAX_FILES as usize { bail!("This preview limits one repository to 100,000 files."); }
    }
    if !files.iter().any(|file| file.path == MANIFEST) {
        bail!("The selected folder does not contain a Honeycomb backup manifest.");
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

/// Sends an encrypted backup repository to an already-paired device.
/// The receiving device gets ciphertext only; the vault passphrase is never sent.
pub fn send_backup_repository(repository: &Path, address: &str, expected_peer_id: &str, device_passphrase: &str) -> Result<()> {
    let identity = crate::identity::unlock(device_passphrase)
        .context("Could not unlock this device's trusted identity")?;
    let _ = trusted_peer(expected_peer_id)?;
    let files = collect_repository_files(repository)?;
    let total_bytes: u64 = files.iter().map(|file| file.size).sum();
    let address: SocketAddr = address.trim().parse()
        .context("Enter the receiving device address, for example 192.168.1.20:45821")?;
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(15))
        .context("Could not connect to the receiving device. Check its address, firewall, and listener.")?;
    stream.set_read_timeout(Some(Duration::from_secs(180)))?;
    stream.set_write_timeout(Some(Duration::from_secs(180)))?;
    stream.set_nodelay(true)?;
    let mut transport = initiator_session(&mut stream, &identity, expected_peer_id)?;

    let header = BundleHeader { file_count: files.len() as u32, total_bytes };
    send_secure(&mut transport, &mut stream, &serde_json::to_vec(&header)?)?;
    let mut buffer = vec![0u8; CHUNK_SIZE];
    for entry in &files {
        let metadata = FileMeta { path: entry.path.clone(), size: entry.size, sha256: entry.sha256.clone() };
        send_secure(&mut transport, &mut stream, &serde_json::to_vec(&metadata)?)?;
        let mut file = File::open(&entry.full_path)?;
        let mut remaining = entry.size;
        while remaining > 0 {
            let wanted = remaining.min(CHUNK_SIZE as u64) as usize;
            file.read_exact(&mut buffer[..wanted])
                .with_context(|| format!("Backup file changed or became unreadable: {}", entry.path))?;
            send_secure(&mut transport, &mut stream, &buffer[..wanted])?;
            remaining -= wanted as u64;
        }
        let mut extra = [0u8; 1];
        if file.read(&mut extra)? != 0 { bail!("Backup file changed while it was being transferred: {}", entry.path); }
    }

    let receipt_bytes = receive_secure(&mut transport, &mut stream)
        .context("The receiving device did not confirm the completed backup")?;
    let receipt: TransferReceipt = serde_json::from_slice(&receipt_bytes)?;
    if !receipt.ok { bail!("The receiving device rejected the backup: {}", receipt.message); }
    Ok(())
}

/// Receives one repository from a trusted device and stores it in a new folder.
/// Existing files are never overwritten.
pub fn receive_backup_repository(bind_address: &str, destination_parent: &Path, device_passphrase: &str) -> Result<PathBuf> {
    let identity = crate::identity::unlock(device_passphrase)
        .context("Could not unlock this device's trusted identity")?;
    fs::create_dir_all(destination_parent)?;
    let destination_parent = fs::canonicalize(destination_parent)?;
    let listener = TcpListener::bind(bind_address.trim())
        .context("Could not listen for a peer backup. Check the address, port, and firewall.")?;
    let (mut stream, remote_address) = listener.accept()
        .context("Could not accept the incoming peer backup")?;
    stream.set_read_timeout(Some(Duration::from_secs(180)))?;
    stream.set_write_timeout(Some(Duration::from_secs(180)))?;
    stream.set_nodelay(true)?;
    let (mut transport, peer) = responder_session(&mut stream, &identity)?;

    let header_bytes = receive_secure(&mut transport, &mut stream)?;
    let header: BundleHeader = serde_json::from_slice(&header_bytes)
        .context("Peer sent an invalid backup header")?;
    if header.file_count == 0 || header.file_count > MAX_FILES || header.total_bytes == 0 || header.total_bytes > MAX_TOTAL_BYTES {
        bail!("Incoming backup exceeds this preview's supported limits.");
    }

    // Refuse incoming data unless this sender has an explicit per-friend allocation
    // on the selected destination and the drive still has enough real free space.
    crate::storage::check_incoming(&destination_parent, &peer.device_id, header.total_bytes)?;

    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let staging = destination_parent.join(format!(".honeycomb-staging-{stamp}"));
    fs::create_dir(&staging)?;
    let final_dir = destination_parent.join(format!("Honeycomb-replica-{}-{stamp}", peer.device_id));
    let result = (|| {
        let mut received_total = 0u64;
        let mut saw_manifest = false;
        for _ in 0..header.file_count {
            let metadata_bytes = receive_secure(&mut transport, &mut stream)?;
            let metadata: FileMeta = serde_json::from_slice(&metadata_bytes)
                .context("Peer sent invalid backup-file metadata")?;
            let relative = valid_repo_relative(&metadata.path)?;
            if metadata.size > MAX_FILE_BYTES || metadata.sha256.len() != 64
                || !metadata.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
            { bail!("Incoming backup file metadata is invalid."); }
            received_total = received_total.checked_add(metadata.size).context("Incoming size overflow")?;
            if received_total > header.total_bytes || received_total > MAX_TOTAL_BYTES {
                bail!("Incoming backup is larger than its declared size.");
            }
            if metadata.path == MANIFEST { saw_manifest = true; }
            let target = staging.join(&relative);
            if !target.starts_with(&staging) { bail!("Incoming backup path escaped its destination."); }
            if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; }
            let mut output = OpenOptions::new().write(true).create_new(true).open(&target)
                .with_context(|| format!("Could not create {}", target.display()))?;
            let mut hasher = Sha256::new();
            let mut remaining = metadata.size;
            while remaining > 0 {
                let chunk = receive_secure(&mut transport, &mut stream)?;
                let expected = remaining.min(CHUNK_SIZE as u64) as usize;
                if chunk.len() != expected { bail!("Peer sent an incorrectly sized data chunk."); }
                output.write_all(&chunk)?;
                hasher.update(&chunk);
                remaining -= chunk.len() as u64;
            }
            output.sync_all()?;
            if hex::encode(hasher.finalize()) != metadata.sha256.to_ascii_lowercase() {
                bail!("Backup integrity check failed for {}", metadata.path);
            }
        }
        if !saw_manifest || received_total != header.total_bytes {
            bail!("The received backup is incomplete or has no manifest.");
        }
        fs::rename(&staging, &final_dir).context("Could not finalize the received backup folder")?;
        Ok(())
    })();

    if let Err(error) = result {
        let _ = fs::remove_dir_all(&staging);
        let receipt = TransferReceipt { ok: false, message: format!("{error:#}") };
        let _ = send_secure(&mut transport, &mut stream, &serde_json::to_vec(&receipt)?);
        return Err(error);
    }
    let receipt = TransferReceipt { ok: true, message: format!("Backup received from trusted device {} at {}.", peer.device_id, remote_address) };
    send_secure(&mut transport, &mut stream, &serde_json::to_vec(&receipt)?)?;
    Ok(final_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_paths_that_escape_the_replica_folder() {
        for path in ["../secret", "snapshots/../../secret", "/absolute", "C:\\secret", "other/file"] {
            assert!(valid_repo_relative(path).is_err(), "accepted unsafe path: {path}");
        }
        assert!(valid_repo_relative(MANIFEST).is_ok());
        assert!(valid_repo_relative("snapshots/test/files/item.hny").is_ok());
    }

    #[test]
    fn repository_paths_are_limited_to_backup_contents() {
        assert!(valid_repo_relative(MANIFEST_BACKUP).is_ok());
        assert!(valid_repo_relative("snapshots/123/files/item.hny").is_ok());
        assert!(valid_repo_relative("device-identity.hny").is_err());
    }
}
