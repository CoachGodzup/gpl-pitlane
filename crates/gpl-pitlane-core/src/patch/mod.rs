//! Applies community patches in dependency order.
//!
//! A patch is recorded as applied only after its files are in place. If anything fails, the
//! game goes back to how it was before that patch.

mod download;
mod files;

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::InstallConfig;
use crate::error::{GplError, Result};

/// The ordered list of patches to apply.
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
}

/// What happened to one patch in [`PatchEngine::apply_all`].
#[derive(Debug)]
pub struct PatchOutcome {
    pub patch_id: String,
    pub result: Result<()>,
}

/// Progress callback: patch ID, current step, total steps.
pub type PatchProgress = Box<dyn Fn(&str, u32, u32) + Send + Sync>;

/// The patch engine orchestrates patch application in dependency order.
pub struct PatchEngine {
    manifest: PatchManifest,
}

impl PatchEngine {
    /// Create a new engine from a manifest.
    #[must_use]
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
    #[must_use]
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

    /// Download, verify and apply one patch, then save the new state in the game folder.
    pub fn apply_patch(
        &self,
        patch_id: &str,
        game_path: &Path,
        config: &mut InstallConfig,
        progress: Option<&PatchProgress>,
    ) -> Result<()> {
        let report = |step| {
            if let Some(callback) = progress {
                callback(patch_id, step, 2);
            }
        };

        let patch = self.find_patch(patch_id)?;
        if config.is_patch_applied(patch_id) {
            // Applying it again would replace the backup of the original files.
            return Err(GplError::PatchAlreadyApplied(patch_id.to_string()));
        }
        self.validate_dependencies(patch_id, config)?;
        let (Some(url), Some(sha256)) = (&patch.download_url, &patch.sha256) else {
            return Err(GplError::PatchUnavailable(patch_id.to_string()));
        };

        let repository = game_path.join("repository");
        let backup = repository.join("backups").join(patch_id);
        // Not recorded as applied, so any backup is left over from an interrupted run.
        files::undo(game_path, &backup)?;

        report(0);
        let downloads = repository.join("downloads");
        std::fs::create_dir_all(&downloads)?;
        let archive = downloads.join(patch_id);
        download::fetch(url, sha256, &archive)?;

        report(1);
        files::apply(patch_id, &archive, game_path, &backup)?;
        config.mark_patch_applied(patch_id, &patch.version, Some(backup));
        config.save(game_path)?;
        report(2);
        Ok(())
    }

    /// Try every pending patch in order. One failure does not stop unrelated patches.
    pub fn apply_all(
        &self,
        game_path: &Path,
        config: &mut InstallConfig,
        progress: Option<&PatchProgress>,
    ) -> Vec<PatchOutcome> {
        let pending: Vec<String> = self
            .pending_patches(config)
            .iter()
            .map(|p| p.id.clone())
            .collect();
        pending
            .into_iter()
            .map(|patch_id| PatchOutcome {
                result: self.apply_patch(&patch_id, game_path, config, progress),
                patch_id,
            })
            .collect()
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

#[cfg(test)]
mod tests;
