use std::path::{Path, PathBuf};

use isomage::{TreeNode, cat_node, detect_and_parse_filesystem};

use crate::error::{GplError, Result};

/// Metadata about a detected GPL ISO.
#[derive(Debug, Clone)]
pub struct GplIso {
    root: TreeNode,
    language: Option<GplLanguage>,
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
}

impl std::str::FromStr for GplLanguage {
    type Err = GplError;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_ascii_uppercase().as_str() {
            "US" => Ok(Self::Us),
            "UK" => Ok(Self::Uk),
            "GER" => Ok(Self::Ger),
            "FRA" => Ok(Self::Fra),
            "ITA" => Ok(Self::Ita),
            "SPA" => Ok(Self::Spa),
            _ => Err(GplError::UnknownLanguage(s.to_string())),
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

    let language = detect_language(&root);

    Ok(GplIso { root, language })
}

impl GplIso {
    /// The detected language, or `None` if the disc does not say it clearly.
    #[must_use]
    pub fn language(&self) -> Option<GplLanguage> {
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

        let mut files = Vec::new();
        collect_files(&self.root, Path::new(""), &mut files)?;
        let total = files.len() as u64;

        for (i, (path, node)) in files.iter().enumerate() {
            if let Some(cb) = progress {
                cb(i as u64, total);
            }
            let out_path = target_dir.join(path);
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // Not `extract_node`: it wants a folder, and prints every file to the terminal.
            let mut out = std::fs::File::create(&out_path)?;
            cat_node(&mut file, node, &mut out)
                .map_err(|e| GplError::Iso(format!("Failed to extract {}: {e}", path.display())))?;
        }

        if let Some(cb) = progress {
            cb(total, total);
        }

        Ok(())
    }
}

/// Check if the game program is in this directory.
#[must_use]
pub fn has_game(path: &Path) -> bool {
    path.join("gpl.exe").is_file()
}

/// Check if a directory looks like an existing GPL installation.
#[must_use]
pub fn detect_installation(path: &Path) -> bool {
    has_game(path) || path.join("core.ini").is_file()
}

/// Every file below `node`, with its path. Rejects names that could escape the target folder.
fn collect_files<'a>(
    node: &'a TreeNode,
    parent: &Path,
    files: &mut Vec<(PathBuf, &'a TreeNode)>,
) -> Result<()> {
    for child in &node.children {
        let name = child.name.as_str();
        if matches!(name, "" | "." | "..") || name.contains(['/', '\\', ':', '\0']) {
            return Err(GplError::Iso(format!("Unsafe file name in ISO: {name:?}")));
        }
        let path = parent.join(name);
        if child.is_directory {
            collect_files(child, &path, files)?;
        } else {
            files.push((path, child));
        }
    }
    Ok(())
}

/// Language folders found on the disc. `None` when there are none, or more than one language.
fn detect_language(root: &TreeNode) -> Option<GplLanguage> {
    const FOLDERS: [(&str, GplLanguage); 9] = [
        ("ENU", GplLanguage::Us),
        ("US", GplLanguage::Us),
        ("UK", GplLanguage::Uk),
        ("DEU", GplLanguage::Ger),
        ("GER", GplLanguage::Ger),
        ("FRA", GplLanguage::Fra),
        ("ITA", GplLanguage::Ita),
        ("ESP", GplLanguage::Spa),
        ("SPA", GplLanguage::Spa),
    ];
    let mut found = FOLDERS
        .iter()
        .filter(|(folder, _)| root.find_node(&format!("/{folder}")).is_some())
        .map(|(_, language)| *language);
    let first = found.next()?;
    found.all(|other| other == first).then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disc(folders: &[&str]) -> TreeNode {
        let mut root = TreeNode::new_directory("/".to_string());
        for folder in folders {
            root.add_child(TreeNode::new_directory((*folder).to_string()));
        }
        root
    }

    /// Extract a disc whose only file, `name`, holds the bytes 4..8 of the image.
    fn extract(folder: &str, name: &str, target: &Path) -> Result<()> {
        let image = target.join("disc.iso");
        std::fs::write(&image, b"....DATA....").unwrap();
        let mut dir = TreeNode::new_directory(folder.to_string());
        dir.add_child(TreeNode::new_file_with_location(name.to_string(), 4, 4, 4));
        let mut root = TreeNode::new_directory("/".to_string());
        root.add_child(dir);
        let iso = GplIso {
            root,
            language: None,
        };
        iso.extract_to(&image, &target.join("game"), None)
    }

    #[test]
    fn extracts_files_at_their_path() {
        let dir = tempfile::tempdir().unwrap();
        extract("cars", "car.dat", dir.path()).unwrap();
        let content = std::fs::read(dir.path().join("game/cars/car.dat")).unwrap();
        assert_eq!(content, b"DATA");
    }

    #[test]
    fn refuses_names_that_leave_the_target_folder() {
        let dir = tempfile::tempdir().unwrap();
        assert!(extract("..", "car.dat", dir.path()).is_err());
        assert!(extract("cars", "..\\car.dat", dir.path()).is_err());
        assert!(!dir.path().join("car.dat").exists());
    }

    #[test]
    fn language_comes_from_the_disc_folder() {
        assert_eq!(detect_language(&disc(&["ITA"])), Some(GplLanguage::Ita));
        assert_eq!(
            detect_language(&disc(&["US", "ENU"])),
            Some(GplLanguage::Us)
        );
    }

    #[test]
    fn unclear_language_is_not_guessed() {
        assert_eq!(detect_language(&disc(&["DATA"])), None);
        assert_eq!(detect_language(&disc(&["US", "ITA"])), None);
    }

    #[test]
    fn language_codes_round_trip() {
        for code in ["US", "UK", "GER", "FRA", "ITA", "SPA"] {
            assert_eq!(code.parse::<GplLanguage>().unwrap().to_string(), code);
        }
        assert!("RUS".parse::<GplLanguage>().is_err());
    }
}
