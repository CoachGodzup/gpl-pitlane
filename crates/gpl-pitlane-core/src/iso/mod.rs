use std::path::Path;

use isomage::{TreeNode, detect_and_parse_filesystem, extract_node};

use crate::error::{GplError, Result};

/// Metadata about a detected GPL ISO.
#[derive(Debug, Clone)]
pub struct GplIso {
    root: TreeNode,
    language: GplLanguage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GplLanguage {
    Us,
    Uk,
    Ger,
    Fra,
    Ita,
    Spa,
}

impl GplLanguage {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            GplLanguage::Us => "US",
            GplLanguage::Uk => "UK",
            GplLanguage::Ger => "GER",
            GplLanguage::Fra => "FRA",
            GplLanguage::Ita => "ITA",
            GplLanguage::Spa => "SPA",
        }
    }

    #[must_use]
    pub fn from_iso_label(label: &str) -> Option<Self> {
        let upper = label.to_uppercase();
        if upper.contains("US") || upper.contains("ENU") || upper.contains("ENGLISH") {
            Some(GplLanguage::Us)
        } else if upper.contains("UK") || upper.contains("BRITISH") {
            Some(GplLanguage::Uk)
        } else if upper.contains("GERMAN") || upper.contains("DEUTSCH") {
            Some(GplLanguage::Ger)
        } else if upper.contains("FRAN") || upper.contains("FRANCE") {
            Some(GplLanguage::Fra)
        } else if upper.contains("ITAL") || upper.contains("ITALIANO") {
            Some(GplLanguage::Ita)
        } else if upper.contains("SPAN") || upper.contains("ESPANOL") {
            Some(GplLanguage::Spa)
        } else {
            None
        }
    }
}

impl std::fmt::Display for GplLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Progress callback for ISO operations.
pub type ProgressCallback = Box<dyn Fn(u64, u64) + Send + Sync>;

/// Open and validate a GPL ISO file.
pub fn open_iso(iso_path: &Path) -> Result<GplIso> {
    let mut file = std::fs::File::open(iso_path)
        .map_err(|e| GplError::Iso(format!("Cannot open ISO at {}: {e}", iso_path.display())))?;

    let filename = iso_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("gpl.iso");

    let root = detect_and_parse_filesystem(&mut file, filename)
        .map_err(|e| GplError::Iso(format!("Failed to parse ISO filesystem: {e}")))?;

    // Validate that this looks like a GPL ISO
    let has_gpl_exe = root.find_node("/gpl.exe").is_some()
        || root.find_node("/GPL/gpl.exe").is_some()
        || root.find_node("/GPLSETUP.EXE").is_some()
        || root.find_node("/setup.exe").is_some();

    if !has_gpl_exe {
        return Err(GplError::InvalidGplIso {
            reason: "Could not find gpl.exe or setup.exe in ISO".to_string(),
        });
    }

    // Try to detect language from volume label or file structure
    let language = detect_language(&root);

    Ok(GplIso { root, language })
}

impl GplIso {
    /// List all files in the ISO.
    #[must_use]
    pub fn files(&self) -> Vec<String> {
        collect_files(&self.root, "")
    }

    /// The detected language.
    #[must_use]
    pub fn language(&self) -> GplLanguage {
        self.language
    }

    /// Extract the entire ISO to a target directory.
    pub fn extract_to(
        &self,
        iso_path: &Path,
        target_dir: &Path,
        progress: Option<&ProgressCallback>,
    ) -> Result<()> {
        let mut file = std::fs::File::open(iso_path).map_err(|e| {
            GplError::Iso(format!("Cannot open ISO at {}: {e}", iso_path.display()))
        })?;

        let files = self.files();
        let total = files.len() as u64;

        for (i, file_path) in files.iter().enumerate() {
            if let Some(cb) = progress {
                cb(i as u64, total);
            }

            // Find the node
            let node = self
                .root
                .find_node(file_path)
                .ok_or_else(|| GplError::Iso(format!("Cannot find node: {file_path}")))?;

            if node.is_directory {
                let dir_path = target_dir.join(file_path.trim_start_matches('/'));
                std::fs::create_dir_all(&dir_path)?;
                continue;
            }

            let out_path = target_dir.join(file_path.trim_start_matches('/'));
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let out_str = out_path.to_string_lossy().to_string();
            extract_node(&mut file, node, &out_str)
                .map_err(|e| GplError::Iso(format!("Failed to extract {file_path}: {e}")))?;
        }

        if let Some(cb) = progress {
            cb(total, total);
        }

        Ok(())
    }
}

/// Check if a directory looks like an existing GPL installation.
#[must_use]
pub fn detect_installation(path: &Path) -> bool {
    path.join("gpl.exe").exists() || path.join("core.ini").exists()
}

fn collect_files(node: &TreeNode, prefix: &str) -> Vec<String> {
    let mut files = Vec::new();
    for child in &node.children {
        let path = if prefix.is_empty() {
            format!("/{}", child.name)
        } else {
            format!("{}/{}", prefix, child.name)
        };

        if child.is_directory {
            files.extend(collect_files(child, &path));
        } else {
            files.push(path);
        }
    }
    files
}

fn detect_language(root: &TreeNode) -> GplLanguage {
    // Try volume label
    // Fall back to checking for language-specific files
    if root.find_node("/ENU").is_some() || root.find_node("/US").is_some() {
        return GplLanguage::Us;
    }
    if root.find_node("/UK").is_some() {
        return GplLanguage::Uk;
    }
    if root.find_node("/DEU").is_some() || root.find_node("/GER").is_some() {
        return GplLanguage::Ger;
    }
    if root.find_node("/FRA").is_some() {
        return GplLanguage::Fra;
    }
    if root.find_node("/ITA").is_some() {
        return GplLanguage::Ita;
    }
    if root.find_node("/ESP").is_some() || root.find_node("/SPA").is_some() {
        return GplLanguage::Spa;
    }

    // Default to US
    GplLanguage::Us
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_detection() {
        assert_eq!(GplLanguage::from_iso_label("ENU"), Some(GplLanguage::Us));
        assert_eq!(
            GplLanguage::from_iso_label("Deutsch"),
            Some(GplLanguage::Ger)
        );
        assert_eq!(
            GplLanguage::from_iso_label("Francais"),
            Some(GplLanguage::Fra)
        );
        assert_eq!(
            GplLanguage::from_iso_label("Italiano"),
            Some(GplLanguage::Ita)
        );
        assert_eq!(
            GplLanguage::from_iso_label("Espanol"),
            Some(GplLanguage::Spa)
        );
    }

    #[test]
    fn test_language_display() {
        assert_eq!(GplLanguage::Us.to_string(), "US");
        assert_eq!(GplLanguage::Ger.to_string(), "GER");
    }
}
