# Mod System

GPL Pitlane downloads and installs community mods on top of the base GPL installation. This document describes how mods work, what's available, and how the installer manages them.

## What Is a Mod?

A GPL mod is a complete racing class/season with its own:
- **Cars** — different vehicles with independent physics
- **Sounds** — per-car engine audio
- **Season files** — event schedules and track lists
- **Layouts** — cockpit HUD configurations
- **EXE** — a mod-specific executable (e.g. `gplc65.exe`)

Mods are **not** simply carset swaps (which only change textures). A mod changes the physics, the car roster, and often the season structure.

## Mod Taxonomy

### Season Mods (Formula 1)

| ID | Name | Year | Download |
|----|------|------|----------|
| `gpl55` | GPL 1955 Formula 1 | 1955 | http://55f1.gplworld.de/ |
| `gpl65` | GPL 1965 Formula 1 | 1965 | http://65f1.gplworld.de/ |
| `gpl66` | GPL 1966 Formula 1 | 1966 | http://66f1.gplworld.de/ |
| `gpl67` | GPL 1967 Formula 1 (base) | 1967 | (included with GPL) |
| `gpl67x` | GPL 1967 F1 Extra Mod | 1967 | http://67f1.gplworld.de/ |
| `gpl68` | GPL 1968 Formula 1 | 1968 | http://68f1.gplworld.de/ |
| `gpl69` | GPL 1969 Extra Mod | 1969 | http://69f1.gplworld.de/ |

### Special Mods

| ID | Name | Type | Download |
|----|------|------|----------|
| `gplca66` | GPL 1966 Can-Am | Can-Am | http://canam66.gplworld.de/ |
| `gplca71` | GPL 1971 Can-Am | Can-Am | http://canam71.gplworld.de/ |
| `gplsc67` | GPL 1967 Sports Cars | Sports Cars | http://sportscars67.gplworld.de/ |
| `gplsc71` | GPL 1971 Sports Cars | Sports Cars | http://www.gplworld.de/.../gpl-1971-sportscars |
| `gplct` | GPL Caterham | Caterham | http://www.gplworld.de/.../gpl-caterham |
| `gplrx` | GPL Lancia Stratos | Rally | http://stratos.gplworld.de/ |
| `gpltc` | GPL Thunder Cars | Thunder | http://thundercars.gplworld.de/ |
| `gpln65` | GPL 1965 Night Mod | Night F1 | http://srmz.net/sub/ftommi/ |
| `gpln67` | GPL 1967 Night Mod | Night F1 | http://srmz.net/sub/ftommi/ |
| `gplf2` | GPL 1967 F2 | Formula 2 | http://f2legends.gplworld.de/ |
| `gpllogpl` | Legends of GPL | 20th Anniversary | http://logpl.gplworld.de/ |

## How Mods Work

### Directory Structure

Each mod installs files into the GPL directory following this pattern:

```
C:\Sierra\GPL\
├── gplc65.exe          # Mod-specific executable
├── cars/
│   ├── <modcar>/       # Mod-specific car folders
│   └── ...
├── tracks/             # May include mod-specific tracks
├── seasons/
│   ├── 65season.ini    # Mod-specific season file
│   └── ...
├── Mods/
│   └── GEM+/
│       └── gpl65/      # GEM+ mod folder
│           └── options/  # Patch options for this mod
└── sounds/             # Mod-specific sounds
```

### GEM+ Integration

GEM+ (Grand Prix Legends Enhanced Manager) is required to run mods. It:
1. Patches the base `gpl.exe` with mod-specific physics → creates `gplc65.exe`
2. Manages which carset is active (visual-only variants)
3. Manages which tracks are in the season schedule
4. Applies option patches (60fps, Pribluda, etc.)

GPL Pitlane configures GEM+ automatically when installing a mod.

### Player Profiles

Each mod should have its own player profile to avoid setup conflicts:

```
players/
├── MyName65/           # Profile for 1965 mod
│   └── player.ini
├── MyName67/           # Profile for 1967 mod
│   └── player.ini
└── MyNameCA66/         # Profile for 1966 Can-Am
    └── player.ini
```

## Installer Approach

### Download Strategy

GPL Pitlane does **not** bundle mods. It downloads them on-demand from official community sources:

1. **Mod Registry** — A TOML file listing all available mods with download URLs, sizes, checksums
2. **Download** — Async download via `reqwest` with progress reporting
3. **Extraction** — Extract mod archive to the GPL directory
4. **Configuration** — Update GEM+ profiles, season files, create player profiles

### Mod Registry Format

```toml
[[mods]]
id = "gpl65"
name = "GPL 1965 Formula 1"
version = "2.0.2"
description = "1965 F1 season mod with full car physics"
download_url = "http://65f1.gplworld.de/..."
size_bytes = 52428800
sha256 = "abc123..."
requires_patches = ["papyrus_1_2_0_2"]
category = "formula1"
```

### Installation Flow

```
User selects mod in GUI
    │
    ▼
Check dependencies (patches)
    │ ├── Missing? → Prompt to install patches first
    │ └── OK → Continue
    │
    ▼
Download mod archive
    │
    ▼
Extract to GPL directory
    │
    ▼
Configure GEM+ (if needed)
    │
    ▼
Create player profile
    │
    ▼
Done — mod ready to launch
```

## Known Issues

- Some mod installers have hardcoded paths (e.g. `X:\...\SIERRA\gpl\gpl` instead of `X:\...\SIERRA\gpl`). GPL Pitlane must handle path correction.
- The 67 Patch v1.3 must be installed before mods that depend on its features (long tracks, mod-specific graphics).
- GEM+ must be updated to v2.5.32+ before installing mods that use the 67 Patch features.
