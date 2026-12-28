# Technical Architecture

Dependencies point one way only: front ends know the core, the core knows no front end.

```
 gpl-pitlane-cli      gpl-pitlane-windows (phase 5)      macOS app (later)
        \                      |                              /
         +---------------------+-----------------------------+
                               v
                       gpl-pitlane-core      installation: ISO, INI, state, backup
                               v
                       gpl-pitlane-exe (phase 2)   GEM+ XML + gpl.exe -> new exe
```

| Crate | Status | Responsibility | Must not |
|---|---|---|---|
| `gpl-pitlane-cli` | exists | arguments, terminal output, exit codes | contain installation logic |
| `gpl-pitlane-core` | exists | everything an installation needs | print, ask questions, use OS-specific APIs |
| `gpl-pitlane-exe` | phase 2 | parse GEM+ XML, edit the PE file; bytes in, bytes out | touch disk or network |
| `gpl-pitlane-windows` | phase 5 | native Win32 windows | contain installation logic |

New crates are created when their phase starts, not before.

## Rules

- **Errors**: `thiserror` enums in libraries, `anyhow` in programs. No `unwrap` outside tests.
- **Unsafe**: denied for the whole workspace. The Windows GUI may need a documented exception.
- **Progress**: the core reports through callbacks; each front end decides how to show it.
- **State**: `gpl-pitlane.toml` in the game folder records what was really applied.
- **Dependencies**: versions live only in the root `Cargo.toml`.
- **No async**: downloads are sequential, so a blocking client (`ureq`) is enough.
- **Patches**: only ZIP files with a known SHA-256. Originals and a journal go to
  `repository/backups/<id>/` before the game is touched; any failure undoes the patch.

## Tests

- Unit tests sit next to the code; tests of the public API go in `crates/<name>/tests/`.
- Tests that need game files read `GPL_FIXTURES`. Those files never enter the repo.
- CI runs the tests on Windows and macOS.

## Tools

Run `just` to list the commands, `just check` before every commit.

| File | Used by |
|---|---|
| `rust-toolchain.toml` | rustup: compiler version |
| `Cargo.toml` | cargo: crates, dependency versions, lints, build profiles |
| `.cargo/config.toml` | cargo: Windows linking |
| `clippy.toml`, `rustfmt.toml` | lints, formatting |
| `.config/nextest.toml` | test runner |
| `deny.toml` | dependency checks |
| `bacon.toml` | continuous checks while editing |
| `justfile` | command shortcuts |

Setup on macOS: install [rustup](https://rustup.rs), then `brew install just cargo-nextest cargo-deny bacon`.
