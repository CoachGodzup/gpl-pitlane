# Implementation Roadmap

Phased development plan for GPL Pitlane. Each phase builds on the previous one.

## Phase 0 — Project Scaffold ✅

**Goal**: Working Cargo workspace that compiles.

- [x] Cargo workspace with `gpl-pitlane-core` and `gpl-pitlane-cli`
- [x] `thiserror` error types in core
- [x] Basic CLI with `clap` (install/patch/status subcommands)
- [x] `patch-manifest.toml` with all 16 patches
- [x] CI pipeline: `cargo check`, `cargo clippy`, `cargo fmt`
- [x] `.gitignore` update

## Phase 1 — ISO Reader ✅

**Goal**: Open a GPL ISO, validate it, extract files.

- [x] Integrate `isomage` crate for ISO 9660/UDF parsing
- [x] Validate ISO contains GPL content (`gpl.exe`, `setup.exe`)
- [x] Detect language variant (US/UK/GER/FRA/ITA/SPA)
- [x] Extract all files to target directory with progress callbacks
- [x] `detect_installation()` — check if a path has an existing GPL install
- [x] Unit tests for language detection and config

## Phase 2 — Patch Engine ✅

**Goal**: Apply patches in correct order with backup/rollback.

- [x] `PatchEngine` struct: load manifest, validate dependencies
- [x] Download patches from URLs (async via `reqwest`)
- [x] SHA-256 checksum verification
- [x] File backup before each patch → `repository/<patch_id>/`
- [x] Patch application (zip extraction over game directory)
- [x] Rollback on failure (restore from backup)
- [x] Progress callbacks for GUI integration
- [x] Config state tracking (`gpl-pitlane.toml`)

## Phase 3 — GUI ✅

**Goal**: Tauri-based graphical installer.

- [x] Tauri project setup (`gpl-pitlane-gui` crate)
- [x] Wizard-style install flow (welcome → ISO selection → patches → done)
- [x] Progress bars, log viewer
- [x] Settings page (install path, patch selection)
- [x] Dark theme with racing aesthetic
- [x] Tauri commands bridging to core library
- [x] Error display with retry options

**Deliverable**: `cargo tauri dev` launches the installer GUI.

## Phase 4 — Polish & Distribution 🚧

**Goal**: Production-ready Windows installer.

- [ ] NSIS/MSI installer packaging via Tauri bundler
- [ ] Auto-update mechanism
- [ ] Repair mode (verify + re-apply broken patches)
- [ ] INI schema documentation (`docs/ini-schemas/`)
- [ ] INI editor module for launcher functionality
- [ ] Windows 11 DEP exception setup
- [ ] Desktop shortcut creation
- [ ] Start menu entry
- [ ] Uninstaller

**Deliverable**: Single `.exe` installer downloadable by end users.

---

## Future Phases (after v1.0)

These are confirmed features but postponed until the core Windows installer is stable.

### Mod Manager

Full mod lifecycle management — download, install, configure, switch.

- [ ] Remote mod registry (TOML format) with local cache
- [ ] Async mod download with progress
- [ ] Mod extraction to GPL directory
- [ ] GEM+ profile configuration
- [ ] Player profile creation
- [ ] Mod activation / deactivation
- [ ] `gpl-pitlane mod list/add/remove` CLI commands

**Deliverable**: `gpl-pitlane mod add gpl65` downloads and installs the 1965 mod.

### Controller Optimizer

Automated controller tuning for GPL's DirectInput quirks.

- [ ] Detect connected controllers (DirectInput / XInput)
- [ ] Apply recommended deadzone, saturation, linearity settings
- [ ] Per-controller preset database (Logitech, Thrustmaster, Fanatec, etc.)
- [ ] Force feedback tuning (strength, smoothing, combined/separated)
- [ ] Import/export controller profiles
- [ ] GUI integration — controller setup wizard

**Deliverable**: `gpl-pitlane controller --detect` profiles your wheel automatically.

### Linux Support

GPL via Wine/Proton — proven compatible with the right tweaks.

- [ ] Wine/Proton prefix setup and configuration
- [ ] Recommended Wine version detection (6.0.3 / 9.0 confirmed working)
- [ ] Fixed CPU/GPU clocks, single-core pinning via `taskset`
- [ ] Rasterizer selection (OpenGL vs D3D V2)
- [ ] Sound and force feedback quirks handling
- [ ] GEM+ under Wine compatibility
- [ ] Steam Deck integration (per-game TDP/FPS/FSR tuning)
- [ ] Lutris / Heroic launcher integration

**Deliverable**: `gpl-pitlane` runs natively on Linux/Steam Deck.

### macOS Support

GPL on Apple Silicon — the hard problem.

- [ ] Rosetta 2 lifecycle management (full support through macOS 27, limited after)
- [ ] Wine/CrossOver FEX without Rosetta (native ARM64 Wine path)
- [ ] Parallels x86 VM evaluation (likely too slow — 1 vCPU, no USB)
- [ ] Tauri universal-apple-darwin build target
- [ ] Controller support via IOKit/GameController framework
- [ ] Performance benchmarks and feasibility report

**Deliverable**: `gpl-pitlane` runs on macOS (Apple Silicon native or Rosetta).

### Online Integration

iGOR server browser and multiplayer support.

- [ ] iGOR protocol implementation
- [ ] Server browser with ping, player count, mod detection
- [ ] Direct connect to server
- [ ] Favorite servers list
- [ ] Race calendar integration

### Replay Management

Replay analysis and sharing tools.

- [ ] Replay file parser
- [ ] Lap time extraction and comparison
- [ ] Telemetry visualization (speed, RPM, inputs)
- [ ] Replay upload/share to community
- [ ] Broadcast mode (camera controls)
