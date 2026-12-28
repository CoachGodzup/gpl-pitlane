use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{GplError, Result};

/// Main configuration file stored in the GPL installation directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallConfig {
    pub install: InstallInfo,
    #[serde(default)]
    pub patches: std::collections::HashMap<String, PatchState>,
    #[serde(default)]
    pub mods: std::collections::HashMap<String, ModState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallInfo {
    pub version: String,
    pub game_path: PathBuf,
    pub language: String,
    pub installed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchState {
    pub applied: bool,
    pub version: String,
    pub applied_at: String,
    pub backup_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModState {
    pub installed: bool,
    pub version: String,
    pub installed_at: String,
}

impl InstallConfig {
    /// Create a new config for a fresh installation.
    #[must_use]
    pub fn new(game_path: PathBuf, language: &str) -> Self {
        Self {
            install: InstallInfo {
                version: env!("CARGO_PKG_VERSION").to_string(),
                game_path,
                language: language.to_string(),
                installed_at: chrono_free_now(),
            },
            patches: std::collections::HashMap::new(),
            mods: std::collections::HashMap::new(),
        }
    }

    /// Load config from a GPL installation directory.
    pub fn load(game_path: &Path) -> Result<Self> {
        let config_path = game_path.join("gpl-pitlane.toml");
        if !config_path.exists() {
            return Err(GplError::Config(format!(
                "No gpl-pitlane.toml found at {}",
                config_path.display()
            )));
        }
        let content = std::fs::read_to_string(&config_path)?;
        let config: Self = toml::from_str(&content)?;
        Ok(config)
    }

    /// Save config to the GPL installation directory.
    pub fn save(&self, game_path: &Path) -> Result<()> {
        let config_path = game_path.join("gpl-pitlane.toml");
        let content = toml::to_string_pretty(self)
            .map_err(|e| GplError::Config(format!("Failed to serialize config: {e}")))?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }

    /// Check if a patch has been applied.
    #[must_use]
    pub fn is_patch_applied(&self, patch_id: &str) -> bool {
        self.patches.get(patch_id).is_some_and(|p| p.applied)
    }

    /// Mark a patch as applied.
    pub fn mark_patch_applied(
        &mut self,
        patch_id: &str,
        version: &str,
        backup_path: Option<PathBuf>,
    ) {
        self.patches.insert(
            patch_id.to_string(),
            PatchState {
                applied: true,
                version: version.to_string(),
                applied_at: chrono_free_now(),
                backup_path,
            },
        );
    }

    /// Check if a mod is installed.
    #[must_use]
    pub fn is_mod_installed(&self, mod_id: &str) -> bool {
        self.mods.get(mod_id).is_some_and(|m| m.installed)
    }

    /// Mark a mod as installed.
    pub fn mark_mod_installed(&mut self, mod_id: &str, version: &str) {
        self.mods.insert(
            mod_id.to_string(),
            ModState {
                installed: true,
                version: version.to_string(),
                installed_at: chrono_free_now(),
            },
        );
    }
}

/// A registry of available mods for download.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModRegistry {
    pub mods: Vec<ModEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub download_url: String,
    pub size_bytes: u64,
    pub sha256: Option<String>,
    #[serde(default)]
    pub requires_patches: Vec<String>,
}

impl ModRegistry {
    pub fn parse(s: &str) -> Result<Self> {
        let registry: Self = toml::from_str(s)?;
        Ok(registry)
    }

    #[must_use]
    pub fn find(&self, id: &str) -> Option<&ModEntry> {
        self.mods.iter().find(|m| m.id == id)
    }
}

/// Simple timestamp without chrono dependency.
fn chrono_free_now() -> String {
    // Use a simple ISO-like timestamp
    // For a real app we'd use chrono or time crate
    format!(
        "{:?}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_new_config() {
        let config = InstallConfig::new(PathBuf::from("C:\\Sierra\\GPL"), "US");
        assert_eq!(config.install.language, "US");
        assert!(config.patches.is_empty());
        assert!(config.mods.is_empty());
    }

    #[test]
    fn test_mark_patch() {
        let mut config = InstallConfig::new(PathBuf::from("C:\\Sierra\\GPL"), "US");
        assert!(!config.is_patch_applied("papyrus_1_2_0_2"));

        config.mark_patch_applied("papyrus_1_2_0_2", "1.2.0.2", None);
        assert!(config.is_patch_applied("papyrus_1_2_0_2"));
    }

    #[test]
    fn test_mod_registry_parse() {
        let toml_str = r#"
[[mods]]
id = "gpl55"
name = "GPL 1955 Formula 1"
version = "1.0"
description = "1955 F1 season mod"
download_url = "http://example.com/gpl55.zip"
size_bytes = 52428800
"#;
        let registry = ModRegistry::parse(toml_str).unwrap();
        assert_eq!(registry.mods.len(), 1);
        assert_eq!(registry.mods[0].id, "gpl55");
    }
}
