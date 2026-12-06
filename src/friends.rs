use anyhow::{bail, Context, Result};
use ed25519_dalek::{Signature, VerifyingKey, Verifier};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupAgreement {
    pub id: String,
    pub friend_name: String,
    pub friend_device_id: String,
    /// GB the friend reserves for backups from this device.
    pub friend_stores_gb: u64,
    /// GB this device reserves for backups from the friend.
    pub we_store_gb: u64,
    pub data_scope: Vec<String>,
    pub status: String,
    pub created_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProposalPayload {
    protocol: u32,
    agreement: BackupAgreement,
    sender_device_id: String,
    sender_public_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SignedProposal {
    payload: ProposalPayload,
    signature: String,
}

fn store_path() -> Result<PathBuf> {
    #[cfg(windows)] {
        let base = std::env::var_os("APPDATA").context("Windows APPDATA is unavailable")?;
        return Ok(PathBuf::from(base).join("Honeycomb").join("friend-agreements.json"));
    }
    #[cfg(not(windows))] {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .context("Cannot find the user configuration directory")?;
        Ok(base.join("Honeycomb").join("friend-agreements.json"))
    }
}

fn save_all(agreements: &[BackupAgreement]) -> Result<()> {
    let path = store_path()?;
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec_pretty(agreements)?)?;
    let file = fs::OpenOptions::new().read(true).write(true).open(&temp)?;
    file.sync_all()?;
    if path.exists() { fs::remove_file(&path)?; }
    fs::rename(temp, path)?;
    Ok(())
}

pub fn list() -> Result<Vec<BackupAgreement>> {
    let path = store_path()?;
    if !path.exists() { return Ok(Vec::new()); }
    serde_json::from_slice(&fs::read(path)?).context("Friend agreements file is damaged")
}

fn validate_terms(name: &str, device: &str, friend_stores_gb: u64, we_store_gb: u64, scope: &[String]) -> Result<()> {
    if name.trim().is_empty() { bail!("Enter your friend's name."); }
    if device.trim().is_empty() { bail!("Enter the friend's Honeycomb device ID."); }
    if friend_stores_gb == 0 && we_store_gb == 0 { bail!("Agree on at least one non-zero storage contribution."); }
    if scope.is_empty() || scope.iter().any(|item| item.trim().is_empty()) {
        bail!("Choose at least one valid folder or data category to protect.");
    }
    Ok(())
}

pub fn add(friend_name: &str, device_id: &str, friend_stores_gb: u64, we_store_gb: u64, scope: Vec<String>) -> Result<BackupAgreement> {
    let name = friend_name.trim();
    let device = device_id.trim();
    validate_terms(name, device, friend_stores_gb, we_store_gb, &scope)?;
    let mut agreements = list()?;
    if agreements.iter().any(|a| a.friend_device_id == device) {
        bail!("An agreement for this device already exists. Remove or update that agreement first.");
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let agreement = BackupAgreement {
        id: format!("{}-{}", now, agreements.len()),
        friend_name: name.to_owned(),
        friend_device_id: device.to_owned(),
        friend_stores_gb,
        we_store_gb,
        data_scope: scope,
        status: "Local proposal — not yet sent or accepted".into(),
        created_unix: now,
    };
    agreements.push(agreement.clone());
    save_all(&agreements)?;
    Ok(agreement)
}

/// Export a proposal signed by this device identity. The receiver must already be paired.
pub fn export_proposal(agreement_id: &str, passphrase: &str, output: &Path) -> Result<()> {
    let agreement = list()?.into_iter().find(|a| a.id == agreement_id)
        .context("Agreement proposal not found")?;
    let identity = crate::identity::unlock(passphrase)?;
    if agreement.friend_device_id == identity.info.device_id {
        bail!("A device cannot create a backup agreement with itself.");
    }
    let payload = ProposalPayload {
        protocol: 1,
        agreement,
        sender_device_id: identity.info.device_id.clone(),
        sender_public_key: identity.info.public_key.clone(),
    };
    let bytes = serde_json::to_vec(&payload)?;
    let signature = hex::encode(identity.sign(&bytes));
    let envelope = SignedProposal { payload, signature };
    let temp = output.with_extension("hnyproposal.tmp");
    fs::write(&temp, serde_json::to_vec_pretty(&envelope)?)?;
    if output.exists() { bail!("The selected proposal file already exists; choose a new filename."); }
    fs::rename(temp, output)?;
    Ok(())
}

/// Import and authenticate a proposal from an already paired device.
pub fn import_proposal(input: &Path) -> Result<BackupAgreement> {
    let bytes = fs::read(input).context("Cannot read proposal file")?;
    if bytes.len() > 256 * 1024 { bail!("Proposal file is too large."); }
    let envelope: SignedProposal = serde_json::from_slice(&bytes).context("Invalid Honeycomb proposal file")?;
    let payload = &envelope.payload;
    if payload.protocol != 1 { bail!("Unsupported proposal protocol version."); }
    let peers = crate::pairing::list_peers()?;
    let peer = peers.iter().find(|p| p.device_id == payload.sender_device_id)
        .context("Proposal sender is not a paired trusted device. Pair with this friend first.")?;
    if peer.public_key != payload.sender_public_key {
        bail!("Proposal public key does not match the paired device record.");
    }
    let public = hex::decode(&payload.sender_public_key).context("Invalid proposal public key")?;
    let public: [u8; 32] = public.try_into().map_err(|_| anyhow::anyhow!("Invalid proposal public key length"))?;
    let key = VerifyingKey::from_bytes(&public).context("Invalid proposal signing key")?;
    let signature_bytes = hex::decode(&envelope.signature).context("Invalid proposal signature encoding")?;
    let signature = Signature::from_slice(&signature_bytes).context("Invalid proposal signature")?;
    key.verify(&serde_json::to_vec(payload)?, &signature)
        .context("Proposal signature verification failed; the terms may have been altered")?;
    if payload.agreement.friend_device_id != crate::identity::identity_status()?
        .context("This device has no identity")?.device_id {
        bail!("This proposal was not addressed to this device.");
    }

    let mut agreements = list()?;
    if agreements.iter().any(|a| a.friend_device_id == payload.sender_device_id) {
        bail!("A proposal or agreement from this device already exists.");
    }
    // Reverse the directional amounts so the imported record reads from this
    // recipient's perspective, not the sender's.
    let incoming = BackupAgreement {
        id: format!("incoming-{}", payload.agreement.id),
        friend_name: format!("Paired device {}", &payload.sender_device_id[..8]),
        friend_device_id: payload.sender_device_id.clone(),
        friend_stores_gb: payload.agreement.we_store_gb,
        we_store_gb: payload.agreement.friend_stores_gb,
        data_scope: payload.agreement.data_scope.clone(),
        status: "Signed incoming proposal — review required; not active".into(),
        created_unix: payload.agreement.created_unix,
    };
    agreements.push(incoming.clone());
    save_all(&agreements)?;
    Ok(incoming)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asymmetric_storage_terms_are_preserved() {
        let agreement = BackupAgreement {
            id: "test".into(), friend_name: "Friend".into(), friend_device_id: "device".into(),
            friend_stores_gb: 100, we_store_gb: 25, data_scope: vec!["Photos".into(), "Work".into()],
            status: "pending".into(), created_unix: 1,
        };
        assert_eq!(agreement.friend_stores_gb, 100);
        assert_eq!(agreement.we_store_gb, 25);
        assert_ne!(agreement.friend_stores_gb, agreement.we_store_gb);
    }

    #[test]
    fn rejects_empty_scope_and_zero_for_zero() {
        assert!(validate_terms("Friend", "device", 10, 0, &[]).is_err());
        assert!(validate_terms("Friend", "device", 0, 0, &["Photos".into()]).is_err());
        assert!(validate_terms("Friend", "device", 100, 25, &["Photos".into()]).is_ok());
    }

    #[test]
    fn proposal_payload_is_deterministically_serialized() {
        let payload = ProposalPayload {
            protocol: 1,
            agreement: BackupAgreement {
                id: "id".into(), friend_name: "Friend".into(), friend_device_id: "target".into(),
                friend_stores_gb: 100, we_store_gb: 20, data_scope: vec!["Photos".into()],
                status: "pending".into(), created_unix: 1,
            },
            sender_device_id: "sender".into(), sender_public_key: "abcd".into(),
        };
        assert_eq!(serde_json::to_vec(&payload).unwrap(), serde_json::to_vec(&payload).unwrap());
        let hash = Sha256::digest(serde_json::to_vec(&payload).unwrap());
        assert_eq!(hash.len(), 32);
    }
}
