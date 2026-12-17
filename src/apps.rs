use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

const REGISTRY_FILE: &str = "applications/registry.json";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeKind {
    Native,
    Web,
    WindowsCompatibility,
    LinuxContainer,
    AndroidEmulator,
    HoneycombModule,
}

impl RuntimeKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Native => "Native application",
            Self::Web => "Web application",
            Self::WindowsCompatibility => "Windows compatibility layer (not yet installed)",
            Self::LinuxContainer => "Linux container (not yet installed)",
            Self::AndroidEmulator => "Android runtime (not yet installed)",
            Self::HoneycombModule => "Honeycomb module",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppManifest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub version: String,
    pub runtime: RuntimeKind,
    #[serde(default)]
    pub launch_url: Option<String>,
    #[serde(default)]
    pub entrypoint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledApp {
    pub manifest: AppManifest,
    pub installed_at: String,
    pub data_directory: String,
    pub source_manifest: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppRegistry {
    pub schema_version: u32,
    pub applications: Vec<InstalledApp>,
    /// One-time seed marker so removing an optional integration is respected.
    #[serde(default)]
    pub integration_catalog_seeded: bool,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 &&
        id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

fn validate_manifest(manifest: &AppManifest) -> Result<()> {
    if !valid_id(&manifest.id) { bail!("App ID must contain only letters, numbers, dots, underscores, or hyphens."); }
    if manifest.name.trim().is_empty() || manifest.name.len() > 80 { bail!("App name must be between 1 and 80 characters."); }
    if manifest.version.trim().is_empty() || manifest.version.len() > 40 { bail!("App version is missing or too long."); }
    if manifest.description.len() > 500 { bail!("App description is too long (500 characters maximum)."); }
    if let Some(url) = &manifest.launch_url {
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            bail!("A web app launch URL must start with http:// or https://.");
        }
    }
    if manifest.runtime == RuntimeKind::Web && manifest.launch_url.is_none() {
        bail!("A web app manifest must include launch_url.");
    }
    if manifest.runtime != RuntimeKind::Web && manifest.launch_url.is_some() {
        bail!("Only web runtime manifests may define launch_url.");
    }
    if let Some(entry) = &manifest.entrypoint {
        let path = Path::new(entry);
        if path.is_absolute() || path.components().any(|part| matches!(part, std::path::Component::ParentDir)) {
            bail!("Entrypoint must be a relative path inside the app package.");
        }
    }
    Ok(())
}

fn registry_path() -> Result<PathBuf> {
    let root = crate::workspace::root()?.join("applications");
    fs::create_dir_all(&root)?;
    Ok(root.join("registry.json"))
}

pub fn load_registry() -> Result<AppRegistry> {
    let path = registry_path()?;
    if !path.exists() {
        let mut registry = AppRegistry { schema_version: 1, applications: Vec::new(), integration_catalog_seeded: true };
        registry.applications.push(InstalledApp {
            manifest: AppManifest {
                id: "org.honeycomb.promise-project".into(),
                name: "Bible AI".into(),
                description: "The Promise Project Scripture-guided study companion.".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                runtime: RuntimeKind::HoneycombModule,
                launch_url: None,
                entrypoint: None,
            },
            installed_at: chrono::Utc::now().to_rfc3339(),
            data_directory: "Bible AI".into(),
            source_manifest: None,
        });
        registry.applications.push(InstalledApp {
            manifest: AppManifest {
                id: "org.honeycomb.community.element".into(),
                name: "Honeycomb Community".into(),
                description: "Federated community and messaging through the Element Matrix client. Choose your homeserver when signing in.".into(),
                version: "1.0.0".into(),
                runtime: RuntimeKind::Web,
                launch_url: Some("https://app.element.io".into()),
                entrypoint: None,
            },
            installed_at: chrono::Utc::now().to_rfc3339(),
            data_directory: "applications/installed/org.honeycomb.community.element".into(),
            source_manifest: None,
        });
        save_registry(&registry)?;
        return Ok(registry);
    }
    let bytes = fs::read(path)?;
    let mut registry: AppRegistry = serde_json::from_slice(&bytes).context("Application registry is damaged")?;
    if registry.schema_version != 1 { bail!("This application registry version is not supported."); }
    if !registry.integration_catalog_seeded {
        if !registry.applications.iter().any(|app| app.manifest.id == "org.honeycomb.community.element") {
            registry.applications.push(InstalledApp {
                manifest: AppManifest {
                    id: "org.honeycomb.community.element".into(),
                    name: "Honeycomb Community".into(),
                    description: "Federated community and messaging through the Element Matrix client. Choose your homeserver when signing in.".into(),
                    version: "1.0.0".into(),
                    runtime: RuntimeKind::Web,
                    launch_url: Some("https://app.element.io".into()),
                    entrypoint: None,
                },
                installed_at: chrono::Utc::now().to_rfc3339(),
                data_directory: "applications/installed/org.honeycomb.community.element".into(),
                source_manifest: None,
            });
        }
        registry.integration_catalog_seeded = true;
        save_registry(&registry)?;
    }
    Ok(registry)
}

pub fn save_registry(registry: &AppRegistry) -> Result<()> {
    let path = registry_path()?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, serde_json::to_vec_pretty(registry)?)?;
    if path.exists() {
        let backup = path.with_extension("json.bak");
        if backup.exists() { fs::remove_file(&backup)?; }
        fs::rename(&path, &backup).context("Could not stage the previous app registry")?;
        match fs::rename(&temp, &path) {
            Ok(()) => { fs::remove_file(backup)?; }
            Err(error) => {
                let _ = fs::rename(&backup, &path);
                let _ = fs::remove_file(&temp);
                return Err(error).context("Could not replace app registry; previous copy restored when possible");
            }
        }
    } else {
        fs::rename(&temp, &path)?;
    }
    Ok(())
}

pub fn install_manifest(path: &Path, registry: &mut AppRegistry) -> Result<String> {
    let bytes = fs::read(path).context("Could not read the selected app manifest")?;
    if bytes.len() > 64 * 1024 { bail!("App manifest exceeds the 64 KB safety limit."); }
    let manifest: AppManifest = serde_json::from_slice(&bytes).context("Manifest is not valid Honeycomb app JSON")?;
    validate_manifest(&manifest)?;
    if registry.applications.iter().any(|app| app.manifest.id == manifest.id) {
        bail!("An app with this ID is already installed. Remove it before replacing it.");
    }
    let app_root = crate::workspace::root()?.join("applications").join("installed").join(&manifest.id);
    fs::create_dir_all(&app_root).context("Could not create this app's private data folder")?;
    let relative_data = PathBuf::from("applications").join("installed").join(&manifest.id);
    registry.applications.push(InstalledApp {
        manifest: manifest.clone(),
        installed_at: chrono::Utc::now().to_rfc3339(),
        data_directory: relative_data.to_string_lossy().to_string(),
        source_manifest: Some(path.to_string_lossy().to_string()),
    });
    if let Err(error) = save_registry(registry) {
        registry.applications.retain(|app| app.manifest.id != manifest.id);
        return Err(error);
    }
    Ok(format!("Installed {} as a Honeycomb tile. Runtime: {}.", manifest.name, manifest.runtime.label()))
}

pub fn uninstall(id: &str, registry: &mut AppRegistry) -> Result<()> {
    if id == "org.honeycomb.promise-project" { bail!("Built-in Honeycomb modules cannot be removed from the app manager."); }
    let index = registry.applications.iter().position(|app| app.manifest.id == id)
        .context("Installed application was not found")?;
    registry.applications.remove(index);
    save_registry(registry)?;
    // App data is intentionally retained after uninstall to prevent accidental data loss.
    Ok(())
}

pub fn open_app(app: &InstalledApp) -> Result<()> {
    match app.manifest.runtime {
        RuntimeKind::Web => crate::workspace::open_url(app.manifest.launch_url.as_deref().context("Web app has no launch URL")?),
        RuntimeKind::HoneycombModule if app.manifest.id == "org.honeycomb.promise-project" => Ok(()),
        RuntimeKind::Native => anyhow::bail!("Native app launching is not enabled for third-party manifests yet. Use the trusted system package manager for native software."),
        RuntimeKind::WindowsCompatibility => anyhow::bail!("The Windows compatibility runtime is not installed yet. This tile is registered, but cannot launch this app."),
        RuntimeKind::LinuxContainer => anyhow::bail!("The Linux container runtime is not installed yet. This tile is registered, but cannot launch this app."),
        RuntimeKind::AndroidEmulator => anyhow::bail!("The Android runtime is not installed yet. This tile is registered, but cannot launch this app."),
        RuntimeKind::HoneycombModule => anyhow::bail!("This Honeycomb module does not yet have a launch handler."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_app_ids_and_urls() {
        let mut manifest = AppManifest {
            id: "../escape".into(), name: "Bad".into(), description: String::new(),
            version: "1".into(), runtime: RuntimeKind::Web,
            launch_url: Some("https://example.com".into()), entrypoint: None,
        };
        assert!(validate_manifest(&manifest).is_err());
        manifest.id = "org.example.demo".into();
        manifest.launch_url = Some("file:///C:/private".into());
        assert!(validate_manifest(&manifest).is_err());
    }

    #[test]
    fn accepts_valid_web_manifest() {
        let manifest = AppManifest {
            id: "org.example.demo".into(), name: "Demo".into(), description: "Example".into(),
            version: "1.0".into(), runtime: RuntimeKind::Web,
            launch_url: Some("https://example.com".into()), entrypoint: None,
        };
        assert!(validate_manifest(&manifest).is_ok());
    }
}
