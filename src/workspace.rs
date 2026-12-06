use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{env, fs, path::{Path, PathBuf}, process::Command};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Profile {
    pub display_name: String,
    pub about: String,
    pub location: String,
}

pub fn root() -> Result<PathBuf> {
    let base = env::var_os("APPDATA").map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(PathBuf::from))
        .context("Could not find the user data directory")?;
    let root = base.join("Honeycomb").join("Space");
    fs::create_dir_all(root.join("Files"))?;
    fs::create_dir_all(root.join("Media"))?;
    Ok(root)
}

pub fn load_profile() -> Result<Profile> {
    let path = root()?.join("profile.json");
    if !path.exists() { return Ok(Profile::default()); }
    let bytes = fs::read(path)?;
    Ok(serde_json::from_slice(&bytes).context("Profile file is damaged")?)
}

pub fn save_profile(profile: &Profile) -> Result<()> {
    let path = root()?.join("profile.json");
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, serde_json::to_vec_pretty(profile)?)?;

    // Windows cannot rename a new file over an existing destination. Keep a
    // rollback copy so a failed replacement never destroys the saved profile.
    if path.exists() {
        let backup = path.with_extension("json.bak");
        if backup.exists() { fs::remove_file(&backup)?; }
        fs::rename(&path, &backup).context("Could not stage the previous profile safely")?;
        match fs::rename(&temp, &path) {
            Ok(()) => { fs::remove_file(backup)?; }
            Err(error) => {
                let _ = fs::rename(&backup, &path);
                let _ = fs::remove_file(&temp);
                return Err(error).context("Could not replace the profile; the previous copy was restored when possible");
            }
        }
    } else {
        fs::rename(&temp, &path).context("Could not save the profile")?;
    }
    Ok(())
}

pub fn files_dir() -> Result<PathBuf> { Ok(root()?.join("Files")) }
pub fn media_dir() -> Result<PathBuf> { Ok(root()?.join("Media")) }

pub fn list_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut items = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() { items.push(path); }
    }
    items.sort();
    Ok(items)
}

pub fn create_document(name: &str, body: &str) -> Result<PathBuf> {
    let clean = safe_name(name)?;
    let filename = if clean.to_lowercase().ends_with(".txt") { clean } else { format!("{clean}.txt") };
    let path = files_dir()?.join(filename);
    if path.exists() { anyhow::bail!("A file with that name already exists."); }
    fs::write(&path, body)?;
    Ok(path)
}

pub fn read_document(path: &Path) -> Result<String> {
    fs::read_to_string(path).context("This file is not a readable UTF-8 text document")
}

pub fn save_document(path: &Path, body: &str) -> Result<()> {
    if path.parent() != Some(files_dir()?.as_path()) {
        anyhow::bail!("Only documents inside Honeycomb Files can be edited here.");
    }
    if !path.is_file() {
        anyhow::bail!("The document no longer exists.");
    }
    // Stage the previous version so a failed replacement never destroys it.
    let file_name = path.file_name().context("Document has no file name")?.to_string_lossy();
    let temp = path.with_file_name(format!(".{file_name}.{}.tmp", std::process::id()));
    let backup = path.with_file_name(format!(".{file_name}.bak"));
    fs::write(&temp, body).context("Could not write the temporary document")?;
    if backup.exists() {
        fs::remove_file(&backup).context("Could not clear an earlier document-save backup")?;
    }
    if let Err(error) = fs::rename(path, &backup) {
        let _ = fs::remove_file(&temp);
        return Err(error).context("Could not safely stage the previous document");
    }
    match fs::rename(&temp, path) {
        Ok(()) => {
            fs::remove_file(&backup).context("Document saved, but its recovery copy could not be removed")?;
            Ok(())
        }
        Err(error) => {
            let restored = fs::rename(&backup, path);
            let _ = fs::remove_file(&temp);
            if let Err(restore_error) = restored {
                anyhow::bail!("Document replacement failed ({error}) and the previous version could not be restored ({restore_error}); recovery copy remains at {}", backup.display());
            }
            Err(error).context("Could not replace the document; the previous version was restored")
        }
    }
}

pub fn import_file(source: &Path, destination: &Path) -> Result<PathBuf> {
    let name = source.file_name().context("Selected file has no name")?;
    let target = destination.join(name);
    if target.exists() { anyhow::bail!("A file with that name already exists in Honeycomb."); }
    fs::copy(source, &target).context("Could not import the selected file")?;
    Ok(target)
}

pub fn rename_file(path: &Path, expected_dir: &Path, new_name: &str) -> Result<PathBuf> {
    if path.parent() != Some(expected_dir) {
        anyhow::bail!("Refusing to rename a file outside this Honeycomb folder.");
    }
    if !path.is_file() {
        anyhow::bail!("The selected file no longer exists.");
    }
    let clean = safe_name(new_name)?;
    let target = expected_dir.join(clean);
    if target == path {
        return Ok(path.to_path_buf());
    }
    if target.exists() {
        anyhow::bail!("A file with that name already exists.");
    }
    fs::rename(path, &target).context("Could not rename the file")?;
    Ok(target)
}

pub fn delete_file(path: &Path, expected_dir: &Path) -> Result<()> {
    if path.parent() != Some(expected_dir) { anyhow::bail!("Refusing to delete a file outside this Honeycomb folder."); }
    if !path.is_file() { anyhow::bail!("The selected file no longer exists."); }
    fs::remove_file(path)?;
    Ok(())
}

pub fn install_freeware_app(package_id: &str) -> Result<()> {
    const ALLOWED: &[&str] = &[
        "TheDocumentFoundation.LibreOffice", "VideoLAN.VLC", "GIMP.GIMP",
        "KDE.Krita", "Audacity.Audacity", "7zip.7zip",
        "BlenderFoundation.Blender", "OBSProject.OBSStudio",
    ];
    if !ALLOWED.contains(&package_id) {
        anyhow::bail!("This application is not in the approved catalogue.");
    }
    Command::new("winget")
        .args(["install", "--id", package_id, "--exact", "--source", "winget"])
        .spawn()
        .context("Windows Package Manager (winget) was not found. Install or update App Installer from Microsoft Store, then try again.")?;
    Ok(())
}

pub fn open_url(url: &str) -> Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        anyhow::bail!("Only web links are allowed.");
    }
    #[cfg(target_os = "windows")]
    { Command::new("cmd").args(["/C", "start", "", url]).spawn()?; }
    #[cfg(target_os = "macos")]
    { Command::new("open").arg(url).spawn()?; }
    #[cfg(all(unix, not(target_os = "macos")))]
    { Command::new("xdg-open").arg(url).spawn()?; }
    Ok(())
}

pub fn open_file(path: &Path) -> Result<()> {
    #[cfg(target_os = "windows")]
    { Command::new("cmd").args(["/C", "start", ""]).arg(path).spawn()?; }
    #[cfg(target_os = "macos")]
    { Command::new("open").arg(path).spawn()?; }
    #[cfg(all(unix, not(target_os = "macos")))]
    { Command::new("xdg-open").arg(path).spawn()?; }
    Ok(())
}

fn safe_name(name: &str) -> Result<String> {
    // Windows rejects names ending in a dot or space. Check the original
    // input before trimming so these invalid names cannot be normalized.
    if name.ends_with('.') || name.ends_with(' ') {
        anyhow::bail!("File names cannot end with a dot or space.");
    }
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 100
        || trimmed.ends_with('.') || trimmed.ends_with(' ')
        || trimmed.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
        anyhow::bail!("Use a simple file name without path characters or trailing dots/spaces.");
    }
    let stem = trimmed.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit() && stem.as_bytes()[3] != b'0');
    if reserved {
        anyhow::bail!("That name is reserved by Windows. Choose a different file name.");
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_path_traversal_names() {
        assert!(safe_name("../outside").is_err());
        assert!(safe_name("folder\\file").is_err());
        assert!(safe_name("my notes").is_ok());
    }

    #[test]
    fn rejects_empty_and_windows_reserved_path_characters() {
        assert!(safe_name("").is_err());
        assert!(safe_name("   ").is_err());
        assert!(safe_name("notes:secret.txt").is_err());
        assert!(safe_name("notes?.txt").is_err());
        assert!(safe_name("a valid name.txt").is_ok());
        assert!(safe_name("CON").is_err());
        assert!(safe_name("con.txt").is_err());
        assert!(safe_name("LPT1.log").is_err());
        assert!(safe_name("notes.").is_err());
        assert!(safe_name("notes ").is_err());
    }
}
