# GPL Pitlane

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows_11-0078d4?style=for-the-badge&logo=windows-11&logoColor=white)
![OpenCode](https://img.shields.io/badge/OpenCode-6C5CE7?style=for-the-badge&logo=openai&logoColor=white)

**🏁 The all-in-one installer for Grand Prix Legends 🏁**

GPL Pitlane is a modern installer written in Rust that makes installing Grand Prix Legends on Windows effortless. Starting from an original game ISO, it installs the game, applies all community patches in the correct order, and lets you download and manage mods — all through a simple interface.

> **Status**: being rebuilt, not usable yet. See the [roadmap](docs/roadmap.md).

## Features

- **ISO Installation** — Reads the original GPL ISO directly, no mounting required
- **Automatic Patching** — Applies all community patches in the correct dependency order
- **Mod Downloads** — Download and install mods (1955, 1965, 1966, 1967, 1968, 1969, Can-Am, Sports Cars, and more)
- **Native GUI** — One lightweight interface per operating system (planned)
- **Multi-Install Profiles** — Manage multiple GPL installations, backup and restore
- **Windows 11 Native** — Built for Windows 11 (future platform support in roadmap, like Steam Deck, Linux or Apple Silicon, depends on feasibility)

## Tech Stack

| Component | Technology |
|-----------|------------|
| Core | Rust |
| GUI | Native Win32 (planned) |
| ISO Reader | `isomage` (pure-Rust ISO 9660/UDF) |
| HTTP/Download | `reqwest` + `tokio` |
| Archive Extraction | `zip` crate |
| Configuration | `serde` + `toml` |

## Documentation

- [Technical Architecture](docs/architecture.md)
- [GPL Folder Structure](docs/gpl-structure.md)
- [Community Patches](docs/patches.md)
- [Mod System](docs/mods.md)
- [Implementation Roadmap](docs/roadmap.md)
- [Vibe Coding Guide](AGENTS.md)

## Requirements

- **Original Grand Prix Legends CD or ISO** — You must own the original game disc or a backup ISO image. GPL Pitlane does **not** provide, distribute, or include the game files. It only installs and patches what you already own.
- **Windows 11** (x86_64)
- **~500 MB free disk space** for the base install + patches (consider more for installing mods)
- **Rust** installed on your machine - for now

## Quick Start (Development)

```bash
# Prerequisites: rustup, then:
brew install just cargo-nextest cargo-deny bacon

just          # list the commands
just check    # run every check
just run --help
```

## License

MIT

## Credits

Thanks to the entire Grand Prix Legends community for keeping this simulator alive for over 25 years. Special thanks to:

- **Papyrus / Sierra** — for creating Grand Prix Legends
- **GPL World** (http://www.gplworld.de/) — the main community hub for mods, patches, and guides
- **GPLPS** (Grand Prix Legends Preservation Society) — for the original installer project
- **GPL Addons / The Fastlane / SRMZ** — for hosting 3000+ addons and keeping the community together
- **All patch and mod authors** — listed throughout the documentation

---

*Built with care by [Matteo Garza](https://github.com/matteo-garza) and [big pickle](https://opencode.ai).* 🏎️
