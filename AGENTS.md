# AGENTS.md — GPL Pitlane Vibe Coding Guide

This file tells opencode agents how to work on this project. Read it before making changes.

## Project Identity

GPL Pitlane is a Rust installer for Grand Prix Legends. It reads a game ISO, installs GPL, applies community patches, and downloads mods. Target platform: **Windows 11** (x86_64-pc-windows-msvc). Future platforms tracked in `docs/roadmap.md`.

## Architecture

- **Cargo workspace** with 3 crates: `gpl-pitlane-core`, `gpl-pitlane-gui` (Tauri), `gpl-pitlane-cli`
- Core crate is **platform-agnostic** — no `win32` APIs directly. Windows-specific code goes behind `#[cfg(target_os = "windows")]`
- GUI communicates with core via Tauri commands (async)
- All patch application goes through `PatchEngine` trait/struct
- Config state lives in `gpl-pitlane.toml` inside the GPL install directory

## Code Style

- Rust: `rustfmt` defaults, `clippy::all` + `clippy::pedantic` — no warnings allowed
- Comments: only for "why", never for "what"
- Commit messages: conventional commits (`feat:`, `fix:`, `docs:`, `refactor:`)
- No `unsafe` without explicit justification and a comment explaining why

## Git Commits

- **Commit atomici, specifici per feature** — un commit = una feature/fix/docs atomica. Non raggruppare feature non correlate nello stesso commit.
- Ogni commit deve essere buildabile (`cargo test` + `cargo clippy -- -D warnings` passano).
- Messaggio in conventional commits con scope opzionale: `feat(controller): supporta DualSense Bluetooth`
- Preferisci 3 commit piccoli e focalizzati a 1 commit gigante. Esempio: `feat(core): ...` + `docs(controller): ...` + `feat(agent): ...` separati.
- Prima di `git push` verifica `git status`, `git diff`, `git log --oneline -10` e pusha solo ciò che è intenzionale.

## Key Rules

- **Never commit ISO files or game assets** — these are user-owned
- **Never hardcode download URLs in source** — use `patch-manifest.toml` or `mod-registry.toml`
- **Every INI edit must be documented** — see `docs/ini-schemas/`
- **Core crate must compile on all platforms** — no Windows-only deps in core
- **Use `thiserror` for library errors, `anyhow` for binary errors**
- **All `.unwrap()` calls must be in tests or `build()` validation functions**

## Testing

```bash
cargo test --workspace              # All tests
cargo clippy --workspace -- -D warnings  # Lint (deny warnings)
cargo fmt --check                   # Format check
```

## INI Editing Policy

GPL's INI files are the configuration backbone. Any code that reads or writes an INI file must:
1. Document the INI schema in `docs/ini-schemas/<filename>.md`
2. Use the `config` module's types for serialization/deserialization
3. Never silently overwrite user customizations

## Dependencies

When adding a new crate:
1. Check if the workspace already uses a similar crate
2. Prefer pure-Rust crates over C bindings when possible
3. Add to `[workspace.dependencies]` in root `Cargo.toml`
4. Run `cargo clippy` after adding

## GPL Domain Knowledge

- Default install path: `C:\Sierra\GPL`
- Patches must be applied in strict order (see `docs/patches.md`)
- DAT files are GPL's archive format (not ZIP) — loose files override DAT contents
- GEM+ is required for mod support (not optional)
- 67 Patch v1.3 is the latest community milestone
- Original game has 7 cars, 11 tracks
- Language variants: US, UK, GER, FRA, ITA, SPA
- The GPLPS GPL Installer (v0.97/beta 1.08) is the predecessor — frozen at 2016 state

## References

Key community resources:
- **GPL World**: http://www.gplworld.de/ — Main community hub, mods, patches, guides
- **GPL Addons**: https://gpladdons.the-fastlane.co.uk/ — Addon database (3000+ entries)
- **The Fastlane**: https://forums.the-fastlane.co.uk/ — Community forums
- **SRMZ**: https://srmz.the-fastlane.co.uk/ — Sim Racing Mirror Zone
- **GPLPS**: https://www.gplps.org/ — Grand Prix Legends Preservation Society

## File Structure

```
gpl-pitlane/
├── Cargo.toml              # Workspace root
├── crates/
│   ├── gpl-pitlane-core/   # Business logic (platform-agnostic)
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── error.rs
│   │   │   ├── iso/        # ISO reading
│   │   │   ├── patch/      # Patch engine
│   │   │   └── config/     # Configuration
│   │   └── patch-manifest.toml
│   └── gpl-pitlane-cli/    # CLI interface
│       └── src/main.rs
├── docs/                   # All documentation
│   ├── architecture.md
│   ├── gpl-structure.md
│   ├── patches.md
│   ├── mods.md
│   ├── roadmap.md
│   └── ini-schemas/
└── AGENTS.md               # This file
```
