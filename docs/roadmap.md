# Implementation Roadmap

Restart plan, 2026-12-28. Replaces the previous phases 0-4: several items were ticked
but do not work (see "Known defects").

## Decisions

- **Windows 11 only** for now. Development happens on macOS; the core only handles files.
- **One Rust core, one thin native GUI per OS.** Windows: Win32 controls from Rust. macOS, later: SwiftUI.
- **Tauri is dropped.**
- **The installer must stay under 20 MB**, checked in CI. It never bundles the game or mods.
- **No kernel drivers.** Never install `papycpu.sys`, `papycpu2.sys`, `papyjoy.sys` or `vcpu2.vxd`.
- **No game files or third-party binaries in this repo.** Tests that need them read a local
  folder from `GPL_FIXTURES` and are reported as skipped when it is missing.

Reference material (manuals, GEM+ XML patches, binaries manifest) lives in the GPL-reborn repo, `docs/`.

## Known defects

- 12 of 16 patches have no `download_url`: `apply_patch` does nothing and marks them as applied.
- 3 patches point to `.exe` files, but the engine opens every download as a ZIP.
- No patch in the manifest has a SHA-256.
- Rollback restores listed files only; files added by a patch are left behind.
- `patch-manifest.toml` has wrong data: Avus and Riverside are listed as original tracks,
  Kyalami and Mexico are missing. `modifies_files` paths were never checked against an install.
- ISO language silently falls back to US. ISO code was never tested on a real disc image.

## Phase 1 - Stop lying

- [ ] `apply_patch` returns an error when a patch has nothing to apply
- [ ] Download requires a SHA-256; reject unknown archive types
- [ ] Unknown ISO language is an error, or an explicit user choice
- [ ] Rollback also removes files added by the patch
- [x] Remove `gpl-pitlane-gui` (Tauri); update README, AGENTS.md and architecture.md
- [ ] Windows job in CI passes (written, not run yet)
- [ ] Evaluate `ureq` instead of `reqwest` + `tokio`

**Done when**: every reported success is backed by a test that checks the files.

## Phase 2 - GEM+ patch engine

- [ ] Parse `<GPLPatch>` XML: `ExeSection`, `BinaryPatch`, `Relocation`, `ResourceString`
- [ ] Read and write PE files, adding and growing sections
- [ ] Relocation types `0x0006` (absolute) and `0x0014` (relative)
- [ ] Update string resources
- [ ] Check the SHA-256 of the input `gpl.exe`; refuse unknown versions
- [ ] Report overlapping writes; keep the order (10/90 and 21/60 overlap in gpl67)
- [ ] Write to a temporary file, then replace; keep the original
- [ ] CLI: `gpl-pitlane exe build` and `gpl-pitlane exe diff`
- [ ] Explain the 21 bytes that still differ in the prototype

**Done when**: `gpl.exe` + the 21 gpl67 patches matches the `gplc67.exe` shipped in GPLPS 1.08,
with every remaining difference documented.

## Phase 3 - Install from the user's ISO

- [ ] Test extraction on a real ISO (**needs a user-supplied copy**)
- [ ] Map the disc layout to the installed layout
- [ ] Rebuild the patch list from what GPLPS 1.08 actually does, one verified entry at a time
- [ ] Decide per patch: apply our own XML, download, or ask the user for the file;
      check redistribution rights
- [ ] Edit `app.ini`, `core.ini`, `player.ini` preserving comments, order, encoding and user values
- [ ] Repair and uninstall
- [ ] Check that GPL starts and keeps correct time on Windows 11 without the Papyrus drivers

**Done when**: from ISO to a finished race on the test PC, using only the CLI.

## Phase 4 - Player Info crash

Reported with GPLPS + GEM+: opening the player screen crashes. Cause unknown.
Test on Windows 11. Change one thing at a time:

- [ ] Record the faulting module and exception code from Event Viewer
- [ ] `gpl.exe` directly vs the GEM+ generated exe
- [ ] Pribluda off vs on (1.1.2.1 supports a single `roglv2.dll` build and not `rastd3d7.dll`)
- [ ] `roglv2.dll` vs `rd3d7v2.dll`
- [ ] NVIDIA vs integrated GPU, if the laptop has both
- [ ] New vs existing player
- [ ] Fix it, or ship a default configuration that avoids it

**Done when**: Player Info opens, saves and closes with every supported renderer.

## Phase 5 - Windows GUI and release

- [ ] Choose the Win32 crate with a small prototype: size, high DPI, keyboard, screen reader
- [ ] Wizard: ISO, folder, options, progress, result; no logic outside the core
- [ ] Clear errors, with a log the user can export
- [ ] Installer with shortcuts and uninstaller, no administrator rights if possible
- [ ] CI fails above 20 MB
- [ ] Code signing: evaluate cost and SmartScreen behaviour

**Done when**: a clean Windows 11 PC goes from download to race without a terminal.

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
- [ ] Native SwiftUI front end over `gpl-pitlane-core`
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
