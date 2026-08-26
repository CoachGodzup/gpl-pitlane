# Implementation Roadmap

Phased development plan for GPL Pitlane. Each phase builds on the previous one.

## Phase 0 — Project Scaffold

**Goal**: Working Cargo workspace that compiles.

- [ ] Cargo workspace with `gpl-pitlane-core` and `gpl-pitlane-cli`
- [ ] `thiserror` error types in core
- [ ] Basic CLI with `clap` (install/patch/status subcommands)
- [ ] `patch-manifest.toml` with all 16 patches
- [ ] CI pipeline: `cargo check`, `cargo clippy`, `cargo fmt`
- [ ] `.gitignore` update (add `target/`, `Cargo.lock` for libs)

**Deliverable**: `cargo build` passes, CLI shows help text.

## Phase 1 — ISO Reader

**Goal**: Open a GPL ISO, validate it, extract files.

- [ ] Integrate `isomage` crate for ISO 9660/UDF parsing
- [ ] Validate ISO contains GPL content (`gpl.exe`, `setup.exe`)
- [ ] Detect language variant (US/UK/GER/FRA/ITA/SPA)
- [ ] Extract all files to target directory with progress callbacks
- [ ] `detect_installation()` — check if a path has an existing GPL install
- [ ] Unit tests with mock ISO fixture

**Deliverable**: `gpl-pitlane install --iso gpl.iso --target C:\GPL` extracts the game.

**Known issue to fix**: `isomage` API requires `&mut file` and a filename string for `detect_and_parse_filesystem()`. Also `extract_node()` takes `&mut file`, a `&TreeNode`, and an output path string.

## Phase 2 — Patch Engine

**Goal**: Apply patches in correct order with backup/rollback.

- [ ] `PatchEngine` struct: load manifest, validate dependencies
- [ ] Download patches from URLs (async via `reqwest`)
- [ ] SHA-256 checksum verification
- [ ] File backup before each patch → `repository/<patch_id>/`
- [ ] Patch application (zip extraction over game directory)
- [ ] Rollback on failure (restore from backup)
- [ ] Progress callbacks for GUI integration
- [ ] Config state tracking (`gpl-pitlane.toml`)

**Deliverable**: `gpl-pitlane patch --all` applies all pending patches.

## Phase 3 — Mod Manager

**Goal**: Download, install, and configure mods.

- [ ] Mod registry format (TOML) and loader
- [ ] Remote registry fetch + local cache
- [ ] Async mod download with progress
- [ ] Mod extraction to GPL directory
- [ ] GEM+ profile configuration
- [ ] Player profile creation
- [ ] Mod activation/deactivation
- [ ] `gpl-pitlane mod list/add/remove` CLI commands

**Deliverable**: `gpl-pitlane mod add gpl65` downloads and installs the 1965 mod.

## Phase 4 — GUI

**Goal**: Tauri-based graphical installer.

- [ ] Tauri project setup with HTML/CSS/JS frontend
- [ ] Wizard-style install flow (welcome → ISO selection → patches → mods → done)
- [ ] Progress bars, log viewer
- [ ] Settings page (install path, mod selection)
- [ ] Dark theme with racing aesthetic
- [ ] Tauri commands bridging to core library
- [ ] Error display with retry options

**Deliverable**: `cargo tauri dev` launches the installer GUI.

## Phase 5 — Polish & Distribution

**Goal**: Production-ready installer.

- [ ] NSIS installer packaging via Tauri bundler
- [ ] Auto-update mechanism
- [ ] Repair mode (verify + re-apply broken patches)
- [ ] INI schema documentation (`docs/ini-schemas/`)
- [ ] INI editor module for launcher functionality
- [ ] Windows 11 DEP exception setup
- [ ] Desktop shortcut creation
- [ ] Start menu entry
- [ ] Uninstaller

**Deliverable**: Single `.exe` installer downloadable by end users.

## Future Phases (out of scope for now)

- **Launcher mode** — INI editing, mod switching, game launch
- **Linux support** — Wine/Proton compatibility
- **macOS support** — Silicon compatibility research needed
- **Online integration** — iGOR server browser
- **Replay management** — replay analysis tools
