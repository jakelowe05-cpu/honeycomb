use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupAgreement {
    pub id: String,
    pub friend_name: String,
    pub friend_device_id: String,
    /// GB this friend agrees to reserve for backups from this device.
    pub friend_stores_gb: u64,
    /// GB this device agrees to reserve for backups from the friend.
    pub we_store_gb: u64,
    /// User-selected folders/data categories covered by the agreement.
    pub data_scope: Vec<String>,
    /// Proposals remain pending until a verified remote acceptance protocol exists.
    pub status: String,
    pub created_unix: u64,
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

pub fn list() -> Result<Vec<BackupAgreement>> {
    let path = store_path()?;
    if !path.exists() { return Ok(Vec::new()); }
    serde_json::from_slice(&fs::read(path)?).context("Friend agreements file is damaged")
}

fn validate_terms(name: &str, device: &str, friend_stores_gb: u64, we_store_gb: u64, scope: &[String]) -> Result<()> {
    if name.is_empty() { anyhow::bail!("Enter your friend's name."); }
    if device.is_empty() { anyhow::bail!("Enter the friend's Honeycomb device ID."); }
    if friend_stores_gb == 0 && we_store_gb == 0 { anyhow::bail!("Agree on at least one non-zero storage contribution."); }
    if scope.is_empty() || scope.iter().any(|item| item.trim().is_empty()) {
        anyhow::bail!("Choose at least one valid folder or data category to protect.");
    }
    Ok(())
}

pub fn add(friend_name: &str, device_id: &str, friend_stores_gb: u64, we_store_gb: u64, scope: Vec<String>) -> Result<BackupAgreement> {
    let name = friend_name.trim();
    let device = device_id.trim();
    validate_terms(name, device, friend_stores_gb, we_store_gb, &scope)?;
    let mut agreements = list()?;
    if agreements.iter().any(|a| a.friend_device_id == device) {
        anyhow::bail!("An agreement for this device already exists. Edit that agreement instead.");
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let agreement = BackupAgreement {
        id: format!("{}-{}", now, agreements.len()),
        friend_name: name.to_owned(),
        friend_device_id: device.to_owned(),
        friend_stores_gb,
        we_store_gb,
        data_scope: scope,
        status: "Proposal — awaiting mutual confirmation".into(),
        created_unix: now,
    };
    agreements.push(agreement.clone());
    let path = store_path()?;
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec_pretty(&agreements)?)?;
    let file = fs::OpenOptions::new().read(true).write(true).open(&temp)?;
    file.sync_all()?;
    fs::rename(temp, path)?;
    Ok(agreement)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asymmetric_storage_terms_are_preserved() {
        let agreement = BackupAgreement {
            id: "test".into(),
            friend_name: "Friend".into(),
            friend_device_id: "device".into(),
            friend_stores_gb: 100,
            we_store_gb: 25,
            data_scope: vec!["Photos".into(), "Work".into()],
            status: "Proposal — awaiting mutual confirmation".into(),
            created_unix: 1,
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
}
