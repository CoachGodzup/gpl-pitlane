---
name: rust-tauri
description: Use when writing or reviewing Rust code for GPL Pitlane, working with Tauri, or debugging workspace compilation issues.
---

# Rust + Tauri Development Skill

Use this skill when implementing features in the GPL Pitlane Rust codebase.

## Workspace Structure

```
gpl-pitlane/
├── Cargo.toml                    # Workspace root
├── crates/
│   ├── gpl-pitlane-core/         # Business logic (platform-agnostic)
│   │   ├── src/
│   │   │   ├── lib.rs            # Re-exports
│   │   │   ├── error.rs          # thiserror types
│   │   │   ├── iso/mod.rs        # ISO reading (isomage)
│   │   │   ├── patch/mod.rs      # Patch engine
│   │   │   └── config/mod.rs     # TOML config
│   │   └── patch-manifest.toml   # Patch definitions
│   └── gpl-pitlane-cli/          # CLI binary
│       └── src/main.rs
```

## isomage API (v2.1)

```rust
use isomage::{detect_and_parse_filesystem, extract_node};
use std::fs::File;

let mut file = File::open("gpl.iso")?;
let root = detect_and_parse_filesystem(&mut file, "gpl.iso")?;
// root is a TreeNode with .children, .name, .is_directory, .size
// Use root.find_node("/gpl.exe") to locate files
extract_node(&mut file, &root, "/output/path")?;
```

## Key Patterns

### Error Handling
```rust
// In core crate (library):
#[derive(Debug, thiserror::Error)]
pub enum GplError {
    #[error("ISO error: {0}")]
    Iso(String),
}

// In CLI/GUI (binary):
use anyhow::Result;
```

### Config State
```rust
// gpl-pitlane.toml lives in the GPL install directory
let config = InstallConfig::load(&game_path)?;
config.mark_patch_applied("patch_id", "1.0", backup_path);
config.save(&game_path)?;
```

## Build Commands
```bash
cargo check --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --check
cargo test --workspace
```

## Adding Dependencies
1. Add to `[workspace.dependencies]` in root `Cargo.toml`
2. Reference with `workspace = true` in crate `Cargo.toml`
3. Run `cargo clippy` after adding
