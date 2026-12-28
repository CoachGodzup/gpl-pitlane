# `just` alone lists the available commands.
default:
    @just --list

# Compile and run the program: just run status --target /path
run *args:
    cargo run -p gpl-pitlane-cli -- {{args}}

# Re-check the code at every save
watch:
    bacon

# Format the code
fmt:
    cargo fmt --all

# Compiler checks and lints
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Run the tests
test *args:
    cargo nextest run --workspace {{args}}

# Type-check for Windows, without producing an .exe
check-windows:
    cargo check --workspace --target x86_64-pc-windows-msvc

# Check dependencies: known vulnerabilities, licenses, sources
deny:
    cargo deny check

# Everything to run before a commit
check: lint test check-windows deny
    cargo fmt --all -- --check

# Optimised build
release:
    cargo build --release -p gpl-pitlane-cli
