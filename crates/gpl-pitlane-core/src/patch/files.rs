//! Copies a patch archive over the game, and can undo it completely.
//!
//! Before touching the game, everything needed to undo the change is written to the backup
//! folder: a copy of each file about to be replaced, and a journal of what will be added.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::error::{GplError, Result};

const JOURNAL: &str = "journal.toml";

/// Names in the game folder that belong to Pitlane: a patch must not write there.
const RESERVED: [&str; 2] = ["repository", "gpl-pitlane.toml"];

/// What a patch changes, with paths relative to the game folder.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Journal {
    /// Files that existed: their original copy is in `original/`.
    replaced: Vec<PathBuf>,
    /// Files that did not exist.
    added: Vec<PathBuf>,
    /// Folders that did not exist, parents first.
    added_dirs: Vec<PathBuf>,
}

/// Copy the content of a ZIP over the game. On error the game is left as it was.
pub(super) fn apply(name: &str, archive: &Path, game: &Path, backup: &Path) -> Result<()> {
    let mut zip = open_zip(name, archive)?;
    let paths = file_paths(name, &mut zip)?;
    write_backup(&paths, game, backup)?;

    if let Err(cause) = extract(&mut zip, &paths, game) {
        return match undo(game, backup) {
            Ok(()) => Err(cause),
            Err(rollback) => Err(GplError::RollbackFailed {
                patch_name: name.to_string(),
                cause: cause.to_string(),
                rollback: rollback.to_string(),
            }),
        };
    }
    Ok(())
}

/// Put the game back as it was before the patch, then delete the backup.
///
/// Also handles a patch interrupted half way. Without a journal the game was never touched.
pub(super) fn undo(game: &Path, backup: &Path) -> Result<()> {
    if !backup.exists() {
        return Ok(());
    }
    let journal_path = backup.join(JOURNAL);
    if journal_path.exists() {
        let journal: Journal = toml::from_str(&std::fs::read_to_string(&journal_path)?)?;
        for path in &journal.replaced {
            std::fs::copy(backup.join("original").join(path), game.join(path))?;
        }
        for path in &journal.added {
            ignore_missing(std::fs::remove_file(game.join(path)))?;
        }
        for path in journal.added_dirs.iter().rev() {
            ignore_missing(std::fs::remove_dir(game.join(path)))?;
        }
    }
    std::fs::remove_dir_all(backup)?;
    Ok(())
}

fn open_zip(name: &str, archive: &Path) -> Result<ZipArchive<File>> {
    let mut magic = Vec::new();
    File::open(archive)?.take(4).read_to_end(&mut magic)?;
    if magic != b"PK\x03\x04" {
        let kind = if magic.starts_with(b"MZ") {
            "a Windows program"
        } else {
            "an unknown file type"
        };
        return Err(patch_error(
            name,
            format!("expected a ZIP archive, found {kind}"),
        ));
    }
    Ok(ZipArchive::new(File::open(archive)?)?)
}

/// The path of each entry, or `None` for folders. Rejects paths outside the game folder.
fn file_paths(name: &str, zip: &mut ZipArchive<File>) -> Result<Vec<Option<PathBuf>>> {
    let mut paths = Vec::new();
    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        let entry_name = entry.name()?.into_owned();
        let path = entry
            .enclosed_name()
            .ok_or_else(|| patch_error(name, format!("unsafe path: {entry_name}")))?;
        let first = path.components().find_map(|part| match part {
            Component::Normal(part) => Some(part.to_string_lossy().to_lowercase()),
            _ => None,
        });
        if first.is_some_and(|first| RESERVED.contains(&first.as_str())) {
            return Err(patch_error(name, format!("reserved path: {entry_name}")));
        }
        paths.push((!entry.is_dir()).then_some(path));
    }
    if paths.iter().all(Option::is_none) {
        return Err(patch_error(name, "the archive has no files".to_string()));
    }
    Ok(paths)
}

fn write_backup(paths: &[Option<PathBuf>], game: &Path, backup: &Path) -> Result<()> {
    let mut journal = Journal::default();
    let mut added_dirs = BTreeSet::new();
    let unique: BTreeSet<&PathBuf> = paths.iter().flatten().collect();

    std::fs::create_dir_all(backup)?;
    for path in unique {
        if game.join(path).exists() {
            let copy = backup.join("original").join(path);
            create_parent(&copy)?;
            std::fs::copy(game.join(path), copy)?;
            journal.replaced.push(path.clone());
        } else {
            journal.added.push(path.clone());
        }
        for dir in path.ancestors().skip(1) {
            if !dir.as_os_str().is_empty() && !game.join(dir).exists() {
                added_dirs.insert(dir.to_path_buf());
            }
        }
    }
    journal.added_dirs = added_dirs.into_iter().collect();

    // Written last and moved into place, so a journal always describes a complete backup.
    let text = toml::to_string(&journal).map_err(|e| GplError::Config(e.to_string()))?;
    let partial = backup.join("journal.part");
    std::fs::write(&partial, text)?;
    std::fs::rename(partial, backup.join(JOURNAL))?;
    Ok(())
}

fn extract(zip: &mut ZipArchive<File>, paths: &[Option<PathBuf>], game: &Path) -> Result<()> {
    for (i, path) in paths.iter().enumerate() {
        let Some(path) = path else { continue };
        let target = game.join(path);
        create_parent(&target)?;
        std::io::copy(&mut zip.by_index(i)?, &mut File::create(target)?)?;
    }
    Ok(())
}

fn create_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

fn ignore_missing(result: std::io::Result<()>) -> std::io::Result<()> {
    match result {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

fn patch_error(name: &str, reason: String) -> GplError {
    GplError::Patch {
        patch_name: name.to_string(),
        reason,
    }
}
