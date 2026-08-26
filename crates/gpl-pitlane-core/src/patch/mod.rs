use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::InstallConfig;
use crate::error::{GplError, Result};

/// The ordered list of patches to apply.
/// Each patch has an ID, a version, dependencies, and an apply function.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchManifest {
    pub patches: Vec<PatchDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchDef {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub download_url: Option<String>,
    pub sha256: Option<String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
    /// Files this patch modifies (for backup/rollback).
    #[serde(default)]
    pub modifies_files: Vec<String>,
}

/// Result of applying a patch.
#[derive(Debug, Serialize)]
pub struct PatchResult {
    pub patch_id: String,
    pub success: bool,
    pub backup_path: Option<PathBuf>,
    pub error: Option<String>,
}

/// Progress callback for patch operations.
pub type PatchProgress = Box<dyn Fn(&str, u32, u32) + Send + Sync>;

/// The patch engine orchestrates patch application in dependency order.
pub struct PatchEngine {
    manifest: PatchManifest,
}

impl PatchEngine {
    /// Create a new engine from a manifest.
    pub fn new(manifest: PatchManifest) -> Self {
        Self { manifest }
    }

    /// Load the built-in patch manifest.
    pub fn from_builtin() -> Result<Self> {
        let manifest_str = include_str!("../../patch-manifest.toml");
        let manifest: PatchManifest = toml::from_str(manifest_str)?;
        Ok(Self::new(manifest))
    }

    /// Get the ordered list of patches that still need to be applied.
    pub fn pending_patches(&self, config: &InstallConfig) -> Vec<&PatchDef> {
        self.manifest
            .patches
            .iter()
            .filter(|p| !config.is_patch_applied(&p.id))
            .collect()
    }

    /// Validate that all dependencies are met for a patch.
    pub fn validate_dependencies(&self, patch_id: &str, config: &InstallConfig) -> Result<()> {
        let patch = self.find_patch(patch_id)?;
        for dep in &patch.depends_on {
            if !config.is_patch_applied(dep) {
                return Err(GplError::PatchDependency(format!(
                    "Patch '{patch_id}' requires '{dep}' to be applied first"
                )));
            }
        }
        Ok(())
    }

    /// Apply a single patch. Downloads if needed, backs up, applies, verifies.
    pub async fn apply_patch(
        &self,
        patch_id: &str,
        game_path: &Path,
        config: &mut InstallConfig,
        progress: Option<&PatchProgress>,
    ) -> Result<PatchResult> {
        let patch = self.find_patch(patch_id)?;

        // Validate dependencies
        self.validate_dependencies(patch_id, config)?;

        if let Some(cb) = progress {
            cb(&patch.id, 0, 100);
        }

        // Create backup directory
        let backup_dir = game_path.join("repository").join(&patch.id);
        if backup_dir.exists() {
            std::fs::remove_dir_all(&backup_dir)?;
        }
        std::fs::create_dir_all(&backup_dir)?;

        // Backup files this patch will modify
        for file in &patch.modifies_files {
            let src = game_path.join(file);
            if src.exists() {
                let dst = backup_dir.join(file);
                if let Some(parent) = dst.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(&src, &dst)?;
            }
        }

        if let Some(cb) = progress {
            cb(&patch.id, 30, 100);
        }

        // Download the patch if it has a URL and isn't already cached
        let patch_content = if let Some(url) = &patch.download_url {
            let cache_path = game_path
                .join("repository")
                .join(format!("{}.zip", patch.id));
            download_patch(url, &cache_path, patch.sha256.as_deref()).await?;
            Some(cache_path)
        } else {
            // Built-in patch (files are embedded or already present)
            None
        };

        if let Some(cb) = progress {
            cb(&patch.id, 60, 100);
        }

        // Apply the patch
        let apply_result = apply_patch_files(patch, game_path, patch_content.as_deref()).await;

        if let Some(cb) = progress {
            cb(&patch.id, 90, 100);
        }

        match apply_result {
            Ok(()) => {
                config.mark_patch_applied(&patch.id, &patch.version, Some(backup_dir.clone()));
                if let Some(cb) = progress {
                    cb(&patch.id, 100, 100);
                }
                Ok(PatchResult {
                    patch_id: patch.id.clone(),
                    success: true,
                    backup_path: Some(backup_dir),
                    error: None,
                })
            }
            Err(e) => {
                // Rollback
                rollback_patch(patch, game_path, &backup_dir)?;
                Ok(PatchResult {
                    patch_id: patch.id.clone(),
                    success: false,
                    backup_path: Some(backup_dir),
                    error: Some(e.to_string()),
                })
            }
        }
    }

    /// Apply all pending patches in order.
    pub async fn apply_all(
        &self,
        game_path: &Path,
        config: &mut InstallConfig,
        progress: Option<&PatchProgress>,
    ) -> Result<Vec<PatchResult>> {
        let mut results = Vec::new();

        for patch in &self.manifest.patches {
            if config.is_patch_applied(&patch.id) {
                continue;
            }

            let result = self
                .apply_patch(&patch.id, game_path, config, progress)
                .await?;
            results.push(result);
        }

        Ok(results)
    }

    fn find_patch(&self, id: &str) -> Result<&PatchDef> {
        self.manifest
            .patches
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| GplError::Patch {
                patch_name: id.to_string(),
                reason: "Patch not found in manifest".to_string(),
            })
    }
}

async fn download_patch(url: &str, cache_path: &Path, expected_sha256: Option<&str>) -> Result<()> {
    if cache_path.exists() {
        // Verify checksum if we have one
        if let Some(expected) = expected_sha256 {
            let actual = file_sha256(cache_path)?;
            if actual != expected {
                std::fs::remove_file(cache_path)?;
            } else {
                return Ok(());
            }
        } else {
            return Ok(());
        }
    }

    let response = reqwest::get(url)
        .await
        .map_err(|e| GplError::Download(e.to_string()))?;

    if !response.status().is_success() {
        return Err(GplError::Download(format!(
            "HTTP {} from {url}",
            response.status()
        )));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| GplError::Download(e.to_string()))?;

    if let Some(parent) = cache_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(cache_path, &bytes)?;

    // Verify checksum
    if let Some(expected) = expected_sha256 {
        let actual = file_sha256(cache_path)?;
        if actual != expected {
            std::fs::remove_file(cache_path)?;
            return Err(GplError::Download(format!(
                "Checksum mismatch: expected {expected}, got {actual}"
            )));
        }
    }

    Ok(())
}

fn file_sha256(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let bytes = std::fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let result = hasher.finalize();
    Ok(hex::encode(result))
}

async fn apply_patch_files(
    _patch: &PatchDef,
    game_path: &Path,
    patch_archive: Option<&Path>,
) -> Result<()> {
    if let Some(archive_path) = patch_archive {
        // Extract zip archive over the game directory
        let file = std::fs::File::open(archive_path)?;
        let mut archive = zip::ZipArchive::new(file)?;

        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let out_path = game_path.join(entry.mangled_name());

            if entry.is_dir() {
                std::fs::create_dir_all(&out_path)?;
            } else {
                if let Some(parent) = out_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut out_file = std::fs::File::create(&out_path)?;
                std::io::copy(&mut entry, &mut out_file)?;
            }
        }
    }

    // For built-in patches, the files are already in the right place
    // (they were part of the ISO extraction or a previous step)

    Ok(())
}

fn rollback_patch(patch: &PatchDef, game_path: &Path, backup_dir: &Path) -> Result<()> {
    for file in &patch.modifies_files {
        let backup = backup_dir.join(file);
        let original = game_path.join(file);
        if backup.exists() {
            if let Some(parent) = original.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(&backup, &original)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::InstallConfig;
    use std::path::PathBuf;

    fn test_manifest() -> PatchManifest {
        PatchManifest {
            patches: vec![
                PatchDef {
                    id: "base".to_string(),
                    name: "Base Patch".to_string(),
                    version: "1.0".to_string(),
                    description: "First patch".to_string(),
                    download_url: None,
                    sha256: None,
                    depends_on: vec![],
                    modifies_files: vec![],
                },
                PatchDef {
                    id: "second".to_string(),
                    name: "Second Patch".to_string(),
                    version: "1.0".to_string(),
                    description: "Depends on base".to_string(),
                    download_url: None,
                    sha256: None,
                    depends_on: vec!["base".to_string()],
                    modifies_files: vec![],
                },
            ],
        }
    }

    #[test]
    fn test_pending_patches() {
        let engine = PatchEngine::new(test_manifest());
        let config = InstallConfig::new(PathBuf::from("."), "US");
        let pending = engine.pending_patches(&config);
        assert_eq!(pending.len(), 2);
        assert_eq!(pending[0].id, "base");
    }

    #[test]
    fn test_dependency_validation() {
        let engine = PatchEngine::new(test_manifest());
        let config = InstallConfig::new(PathBuf::from("."), "US");

        // second requires base, which is not applied
        let result = engine.validate_dependencies("second", &config);
        assert!(result.is_err());
    }

    #[test]
    fn test_dependency_validation_met() {
        let engine = PatchEngine::new(test_manifest());
        let mut config = InstallConfig::new(PathBuf::from("."), "US");
        config.mark_patch_applied("base", "1.0", None);

        let result = engine.validate_dependencies("second", &config);
        assert!(result.is_ok());
    }
}
