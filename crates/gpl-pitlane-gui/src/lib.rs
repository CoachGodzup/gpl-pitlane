use gpl_pitlane_core::config::InstallConfig;
use gpl_pitlane_core::iso;
use gpl_pitlane_core::patch::{PatchEngine, PatchManifest, PatchResult};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::State;

struct AppState {
    game_path: PathBuf,
}

#[derive(Serialize)]
struct InstallStatus {
    installed: bool,
    language: Option<String>,
    game_path: String,
    patches_applied: usize,
    patches_pending: usize,
}

#[derive(Serialize)]
struct PatchInfo {
    id: String,
    name: String,
    version: String,
    description: String,
    applied: bool,
}

#[tauri::command]
fn detect_language(iso_path: String) -> Result<String, String> {
    let path = PathBuf::from(&iso_path);
    let gpl_iso = iso::open_iso(&path).map_err(|e| e.to_string())?;
    Ok(gpl_iso.language().to_string())
}

#[tauri::command]
fn get_status(state: State<'_, AppState>) -> Result<InstallStatus, String> {
    let installed = iso::detect_installation(&state.game_path);
    let config = InstallConfig::load(&state.game_path).ok();

    let (language, patches_applied) = match config {
        Some(ref c) => (
            Some(c.install.language.clone()),
            c.patches.values().filter(|p| p.applied).count(),
        ),
        None => (None, 0),
    };

    let engine = PatchEngine::from_builtin().map_err(|e| e.to_string())?;
    let config_ref = config.unwrap_or_else(|| InstallConfig::new(state.game_path.clone(), "US"));
    let patches_pending = engine.pending_patches(&config_ref).len();

    Ok(InstallStatus {
        installed,
        language,
        game_path: state.game_path.to_string_lossy().to_string(),
        patches_applied,
        patches_pending,
    })
}

#[tauri::command]
fn list_patches() -> Result<Vec<PatchInfo>, String> {
    let engine = PatchEngine::from_builtin().map_err(|e| e.to_string())?;
    let config = InstallConfig::load(Path::new("."))
        .unwrap_or_else(|_| InstallConfig::new(PathBuf::from("."), "US"));

    let pending: Vec<String> = engine
        .pending_patches(&config)
        .iter()
        .map(|p| p.id.clone())
        .collect();

    let manifest_str = include_str!("../../gpl-pitlane-core/patch-manifest.toml");
    let manifest: PatchManifest = toml::from_str(manifest_str).map_err(|e| e.to_string())?;

    Ok(manifest
        .patches
        .iter()
        .map(|p| PatchInfo {
            id: p.id.clone(),
            name: p.name.clone(),
            version: p.version.clone(),
            description: p.description.clone(),
            applied: !pending.contains(&p.id),
        })
        .collect())
}

#[tauri::command]
async fn install_game(
    iso_path: String,
    target_path: String,
    _state: State<'_, AppState>,
) -> Result<String, String> {
    let iso = PathBuf::from(&iso_path);
    let target = PathBuf::from(&target_path);

    std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;

    let gpl_iso = iso::open_iso(&iso).map_err(|e| e.to_string())?;

    gpl_iso
        .extract_to(&iso, &target, None)
        .map_err(|e| e.to_string())?;

    let config = InstallConfig::new(target.clone(), &gpl_iso.language().to_string());
    config.save(&target).map_err(|e| e.to_string())?;

    Ok(format!(
        "GPL extracted to {} ({})",
        target.display(),
        gpl_iso.language()
    ))
}

#[tauri::command]
async fn apply_patches(
    target_path: String,
    _state: State<'_, AppState>,
) -> Result<Vec<PatchResult>, String> {
    let target = PathBuf::from(&target_path);
    let mut config = InstallConfig::load(&target).map_err(|e| e.to_string())?;
    let engine = PatchEngine::from_builtin().map_err(|e| e.to_string())?;

    let results = engine
        .apply_all(&target, &mut config, None)
        .await
        .map_err(|e| e.to_string())?;

    config.save(&target).map_err(|e| e.to_string())?;

    Ok(results)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState {
            game_path: PathBuf::from("C:\\Sierra\\GPL"),
        })
        .invoke_handler(tauri::generate_handler![
            detect_language,
            get_status,
            list_patches,
            install_game,
            apply_patches,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
