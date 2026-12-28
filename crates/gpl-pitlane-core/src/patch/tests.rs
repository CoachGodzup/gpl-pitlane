use std::io::Write;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use zip::write::SimpleFileOptions;

use super::*;

/// A fake game folder with two files.
fn game() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("gpl.exe"), "original").unwrap();
    std::fs::write(dir.path().join("core.ini"), "ini").unwrap();
    dir
}

fn config(game: &TempDir) -> InstallConfig {
    InstallConfig::new(game.path().to_path_buf(), "US")
}

fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, content) in files {
        let stored =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file(*name, stored).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn patch(id: &str, depends_on: &[&str]) -> PatchDef {
    PatchDef {
        id: id.to_string(),
        name: id.to_string(),
        version: "1.0".to_string(),
        description: String::new(),
        download_url: None,
        sha256: None,
        depends_on: depends_on.iter().map(ToString::to_string).collect(),
    }
}

/// An engine with one patch, whose file is already in the download folder: no network needed.
fn engine_with(game: &TempDir, content: &[u8]) -> PatchEngine {
    let downloads = game.path().join("repository/downloads");
    std::fs::create_dir_all(&downloads).unwrap();
    let archive = downloads.join("mod");
    std::fs::write(&archive, content).unwrap();
    let mut def = patch("mod", &[]);
    // Port 0 never answers: the test fails if the engine tries to download.
    def.download_url = Some("http://127.0.0.1:0/".to_string());
    def.sha256 = Some(download::file_sha256(&archive).unwrap());
    PatchEngine::new(PatchManifest { patches: vec![def] })
}

/// Files and folders of the game, without Pitlane's own.
fn snapshot(root: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    fn visit(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, Option<Vec<u8>>)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let relative = path.strip_prefix(root).unwrap().to_path_buf();
            if relative.starts_with("repository") {
                continue;
            }
            if path.is_dir() {
                out.push((relative, None));
                visit(root, &path, out);
            } else {
                out.push((relative, Some(std::fs::read(&path).unwrap())));
            }
        }
    }
    let mut out = Vec::new();
    visit(root, root, &mut out);
    out.sort();
    out
}

#[test]
fn applies_files_and_records_the_patch() {
    let game = game();
    let mut config = config(&game);
    let zip = zip_of(&[("gpl.exe", "patched"), ("tracks/new/new.dat", "track")]);
    engine_with(&game, &zip)
        .apply_patch("mod", game.path(), &mut config, None)
        .unwrap();

    let read = |path: &str| std::fs::read_to_string(game.path().join(path)).unwrap();
    assert_eq!(read("gpl.exe"), "patched");
    assert_eq!(read("tracks/new/new.dat"), "track");
    assert_eq!(read("repository/backups/mod/original/gpl.exe"), "original");
    assert!(
        InstallConfig::load(game.path())
            .unwrap()
            .is_patch_applied("mod")
    );
}

#[test]
fn undo_restores_files_and_removes_added_ones() {
    let game = game();
    let before = snapshot(game.path());
    let archive = game.path().join("repository/mod.zip");
    let backup = game.path().join("repository/backups/mod");
    std::fs::create_dir_all(archive.parent().unwrap()).unwrap();
    let zip = zip_of(&[("gpl.exe", "patched"), ("tracks/new/new.dat", "track")]);
    std::fs::write(&archive, zip).unwrap();

    files::apply("mod", &archive, game.path(), &backup).unwrap();
    assert_ne!(snapshot(game.path()), before);
    files::undo(game.path(), &backup).unwrap();
    assert_eq!(snapshot(game.path()), before);
    assert!(!backup.exists());
}

#[test]
fn a_failure_half_way_leaves_the_game_untouched() {
    let game = game();
    let before = snapshot(game.path());
    let mut config = config(&game);
    // Damage the last file: its CRC no longer matches, after the others were written.
    let mut zip = zip_of(&[
        ("gpl.exe", "patched"),
        ("new/a.dat", "a"),
        ("new/b.dat", "DAMAGE-ME"),
    ]);
    let at = zip.windows(9).position(|w| w == b"DAMAGE-ME").unwrap();
    zip[at] = b'X';

    let result = engine_with(&game, &zip).apply_patch("mod", game.path(), &mut config, None);
    assert!(result.is_err());
    assert_eq!(snapshot(game.path()), before);
    assert!(!config.is_patch_applied("mod"));
}

#[test]
fn an_interrupted_patch_does_not_lose_the_original() {
    let game = game();
    let mut config = config(&game);
    let zip = zip_of(&[("gpl.exe", "patched")]);
    let engine = engine_with(&game, &zip);
    let backup = game.path().join("repository/backups/mod");
    // Files copied, but the program stopped before recording the patch.
    let archive = game.path().join("repository/downloads/mod");
    files::apply("mod", &archive, game.path(), &backup).unwrap();

    engine
        .apply_patch("mod", game.path(), &mut config, None)
        .unwrap();
    let original = std::fs::read_to_string(backup.join("original/gpl.exe")).unwrap();
    assert_eq!(original, "original");
}

#[test]
fn rejects_files_it_cannot_apply() {
    let cases = [
        (b"MZ program".to_vec(), "a Windows program"),
        (b"Rar!".to_vec(), "an unknown file type"),
        (zip_of(&[("../outside.txt", "x")]), "unsafe path"),
        (zip_of(&[("Repository/x", "x")]), "reserved path"),
    ];
    for (content, message) in cases {
        let game = game();
        let before = snapshot(game.path());
        let error = engine_with(&game, &content)
            .apply_patch("mod", game.path(), &mut config(&game), None)
            .unwrap_err()
            .to_string();
        assert!(error.contains(message), "{error}");
        assert_eq!(snapshot(game.path()), before);
    }
}

#[test]
fn a_patch_is_not_applied_twice() {
    let game = game();
    let mut config = config(&game);
    let engine = engine_with(&game, &zip_of(&[("gpl.exe", "patched")]));
    engine
        .apply_patch("mod", game.path(), &mut config, None)
        .unwrap();
    let again = engine.apply_patch("mod", game.path(), &mut config, None);
    assert!(matches!(again, Err(GplError::PatchAlreadyApplied(_))));
}

#[test]
fn a_patch_without_verified_download_is_an_error() {
    let game = game();
    let mut config = config(&game);
    let mut unverified = patch("unverified", &[]);
    unverified.download_url = Some("http://127.0.0.1:0/".to_string());
    let engine = PatchEngine::new(PatchManifest {
        patches: vec![patch("base", &[]), patch("second", &["base"]), unverified],
    });

    let outcomes = engine.apply_all(game.path(), &mut config, None);
    assert!(matches!(
        outcomes[0].result,
        Err(GplError::PatchUnavailable(_))
    ));
    assert!(matches!(
        outcomes[1].result,
        Err(GplError::PatchDependency(_))
    ));
    assert!(matches!(
        outcomes[2].result,
        Err(GplError::PatchUnavailable(_))
    ));
    assert_eq!(engine.pending_patches(&config).len(), 3);
}

#[test]
fn builtin_manifest_is_valid() {
    let engine = PatchEngine::from_builtin().unwrap();
    let mut seen: Vec<&str> = Vec::new();
    for patch in &engine.manifest.patches {
        for dep in &patch.depends_on {
            assert!(seen.contains(&dep.as_str()), "{} before {dep}", patch.id);
        }
        seen.push(&patch.id);
    }
}
