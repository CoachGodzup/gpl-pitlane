# Technical Architecture

## System Overview

```
┌─────────────────────────────────────────────────────────┐
│                    Tauri GUI (WebView)                   │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌────────┐  │
│  │ Install  │  │  Patches │  │   Mods   │  │ Settings│  │
│  │  Wizard  │  │  Manager │  │ Downloader│  │  Page  │  │
│  └────┬─────┘  └────┬─────┘  └────┬─────┘  └───┬────┘  │
│       │              │              │             │       │
│  ─────┴──────────────┴──────────────┴─────────────┴────  │
│                  Tauri Command Bridge                     │
└──────────────────────────┬──────────────────────────────┘
                           │
┌──────────────────────────┴──────────────────────────────┐
│                   gpl-pitlane-core                       │
│                                                         │
│  ┌─────────────┐  ┌──────────────┐  ┌───────────────┐  │
│  │  IsoReader  │  │ PatchEngine  │  │ ModManager    │  │
│  │  (isomage)  │  │ (ordered     │  │ (download,    │  │
│  │             │  │  apply)      │  │  extract,     │  │
│  │             │  │              │  │  configure)   │  │
│  └──────┬──────┘  └──────┬───────┘  └───────┬───────┘  │
│         │                │                   │           │
│  ┌──────┴──────────────┴───────────────────┴───────┐   │
│  │              InstallEngine                        │   │
│  │  (orchestrates: extract → patch → mod → config)  │   │
│  └──────────────────────┬───────────────────────────┘   │
│                         │                               │
│  ┌──────────────────────┴───────────────────────────┐   │
│  │              ConfigManager                        │   │
│  │  (gpl-pitlane.toml, profiles, state)             │   │
│  └──────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────┘
                           │
              ┌────────────┴────────────┐
              │     External Resources   │
              │  ┌─────┐  ┌──────────┐  │
              │  │ ISO │  │ Patch    │  │
              │  │File │  │ Servers  │  │
              │  └─────┘  └──────────┘  │
              │  ┌──────────┐            │
              │  │ Mod      │            │
              │  │ Servers  │            │
              │  └──────────┘            │
              └─────────────────────────┘
```

## Crate Structure

The project is a Cargo workspace with three crates:

```
gpl-pitlane/
├── Cargo.toml              # Workspace root
├── crates/
│   ├── gpl-pitlane-core/   # Business logic (platform-agnostic)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── iso/        # ISO reading and extraction
│   │       ├── patch/      # Patch engine
│   │       ├── mod/        # Mod management
│   │       ├── config/     # Configuration and profiles
│   │       └── error.rs    # Error types (thiserror)
│   │
│   ├── gpl-pitlane-gui/    # Tauri application
│   │   ├── Cargo.toml
│   │   ├── tauri.conf.json
│   │   ├── src/
│   │   │   ├── main.rs     # Tauri entry point
│   │   │   └── commands.rs # Tauri command handlers
│   │   └── ui/             # HTML/CSS/JS frontend
│   │       ├── index.html
│   │       ├── styles/
│   │       └── scripts/
│   │
│   └── gpl-pitlane-cli/    # Headless CLI mode
│       ├── Cargo.toml
│       └── src/
│           └── main.rs
├── docs/                   # Project documentation
├── AGENTS.md               # Vibe coding guide
├── opencode.json           # opencode configuration
└── .opencode/              # opencode agents and skills
```

### Crate Responsibilities

#### `gpl-pitlane-core`

Platform-agnostic business logic. No GUI dependencies, no platform-specific APIs.

- **`iso/`** — ISO 9660/UDF reading via `isomage`. Validates GPL ISOs, extracts files with progress callbacks.
- **`patch/`** — Patch manifest parsing, download, caching, and ordered application. Each patch is a struct implementing a `Patch` trait with `apply()`, `verify()`, `rollback()`.
- **`mod/`** — Mod registry (remote TOML), download management, extraction to GPL directory, GEM+ profile integration.
- **`config/`** — `gpl-pitlane.toml` parsing, install profile management, state tracking (which patches applied, which mods installed).
- **`error.rs`** — All error types using `thiserror`. Core crate never panics.

#### `gpl-pitlane-gui`

Tauri-based desktop application. The WebView renders the UI, Tauri commands bridge to core.

- **`commands.rs`** — Each Tauri command maps to a core function. Commands are async and emit progress events.
- **`ui/`** — Vanilla HTML/CSS/JS. No framework dependencies. Dark theme with racing aesthetic.

#### `gpl-pitlane-cli`

Headless mode for power users and CI testing. Same functionality as GUI but via command-line arguments.

## Key Dependencies

```toml
[workspace.dependencies]
# ISO handling
isomage = "3"

# Async runtime
tokio = { version = "1", features = ["full"] }

# HTTP client
reqwest = { version = "0.12", features = ["stream"] }

# Archive extraction
zip = "2"

# Serialization
serde = { version = "1", features = ["derive"] }
toml = "8"

# Error handling
thiserror = "2"
anyhow = "1"

# Logging
tracing = "0.1"
tracing-subscriber = "0.3"

# GUI
tauri = { version = "2", features = [] }
```

## Data Flow

### Installation Flow

```
1. User selects ISO file
       │
2. IsoReader validates ISO
   ├── Checks for GPL content (gpl.exe, data files)
   ├── Detects language version (US/UK/GER/FRA/ITA/SPA)
   └── Returns ISO metadata
       │
3. InstallEngine extracts base game
   ├── Creates target directory
   ├── Extracts all files from ISO
   └── Writes initial config
       │
4. PatchEngine applies patches (in order)
   ├── Downloads patch archive (if not cached)
   ├── Backs up affected files
   ├── Applies patch
   ├── Verifies patch applied correctly
   └── Moves to next patch
       │
5. ModManager installs selected mods
   ├── Downloads mod archive
   ├── Extracts to Mods/ folder
   ├── Configures GEM+ profiles
   └── Creates mod-specific player profiles
       │
6. Install complete
   ├── Writes final state to config
   ├── Creates desktop shortcuts
   └── Optionally adds DEP exception (Windows)
```

### Patch Application Flow

```
PatchManifest (TOML)
       │
       ▼
┌──────────────┐     ┌──────────────┐     ┌──────────────┐
│   Download   │────▶│    Cache     │────▶│    Apply     │
│  (reqwest)   │     │  (~/.cache/  │     │  (extract +  │
│              │     │   gpl-       │     │   copy)      │
│              │     │   pitlane/)  │     │              │
└──────────────┘     └──────────────┘     └──────────────┘
                                                 │
                                                 ▼
                                          ┌──────────────┐
                                          │   Verify     │
                                          │  (checksum)  │
                                          └──────────────┘
```

## Configuration

### `gpl-pitlane.toml`

Stored in the GPL installation directory. Tracks installation state.

```toml
[install]
version = "0.1.0"
game_path = "C:\\Sierra\\GPL"
language = "US"
installed_at = "2026-01-15T10:30:00Z"

[patches]
# Each entry tracks a patch's applied state
[patches.papyrus_1_2_0_2]
applied = true
version = "1.2.0.2"
applied_at = "2026-01-15T10:31:00Z"
backup_path = "repository/papyrus_1_2_0_2"

[patches.carsound]
applied = true
version = "1.0"
applied_at = "2026-01-15T10:32:00Z"

[mods]
# Installed mods
[mods.gpl65]
installed = true
version = "2.0.2"
installed_at = "2026-01-15T11:00:00Z"

[mods.gpl67extra]
installed = true
version = "2.0"
installed_at = "2026-01-15T11:30:00Z"
```

### `mod-registry.toml`

Remote registry listing available mods. Downloaded and cached locally.

```toml
[[mods]]
id = "gpl55"
name = "GPL 1955 Formula 1"
version = "1.0"
description = "1955 F1 season mod"
download_url = "http://55f1.gplworld.de/..."
size_bytes = 52428800
sha256 = "abc123..."
requires_patches = ["papyrus_1_2_0_2"]
compatible_with = ["gpl67patch"]

[[mods]]
id = "gpl65"
name = "GPL 1965 Formula 1"
version = "2.0.2"
# ...
```

## Error Handling

## Platform Support

**Primary target: Windows 11** (x86_64-pc-windows-msvc)

Future platform support is tracked in the roadmap but constrained by GPL itself:

- **Linux** — feasible via Wine/Proton (`docs/linux.md`, `docs/steam-deck.md`). `gpl.exe` remains x86 Win32 emulated.
- **macOS Apple Silicon** — installer is `universal-apple-darwin` but GPL is a 1998 Windows 98 32-bit x86 game with no native port. **macOS support is best-effort via an external Wine/CrossOver bottle** (`docs/macos.md`): works through macOS 27 via Rosetta 2, requires native ARM64 Wine+FEX after macOS 28. Pitlane only installs/patches; game runtime is external and not guaranteed.

The core crate is designed to be platform-agnostic to ease future porting. All Windows-specific code (DEP exceptions, registry, shortcuts) lives behind `#[cfg(target_os = "windows")]` gates; macOS glue behind `#[cfg(target_os = "macos")]`.

## Error Handling

- **Core crate**: `thiserror` for typed errors. Every public function returns `Result<T, GplError>`.
- **GUI/CLI**: `anyhow` for contextual error chains. Errors displayed to user via GUI notifications or CLI output.
- **No panics in production code**: All `.unwrap()` calls must be in tests or `build()` functions that validate inputs.

## Testing Strategy

| Level | Tool | What |
|-------|------|------|
| Unit | `cargo test` | Patch ordering logic, config parsing, ISO validation |
| Integration | `cargo test --features integration` | Full install flow with mock ISO fixture |
| E2E | Manual / CI | Build installer, test on clean Windows VM |
| Lint | `cargo clippy` | All warnings denied |
| Format | `cargo fmt` | Check in CI |

Test fixtures live in `crates/gpl-pitlane-core/tests/fixtures/` with a minimal mock ISO containing the expected GPL file structure.
