# Community Patches

GPL Pitlane applies patches in a strict, dependency-ordered sequence. This document catalogs every patch, its purpose, source, and order.

## Patch Application Order

Patches must be applied in exactly this order. Some patches depend on previous ones.

### Phase 1: Official Papyrus Patches

These are the original updates released by Papyrus/Sierra.

| # | Patch | Version | Description | Source |
|---|-------|---------|-------------|--------|
| 1 | Papyrus 1.2.0.1 | 1.2.0.1 | First official update. Bug fixes, network improvements. | Included on GPL CD (various) |
| 2 | Direct3D Patch | — | Adds Direct3D renderer support. Replaces software-only rendering. | Included on GPL CD |
| 3 | OpenGL Patch | — | Adds OpenGL renderer support (WiHerr). Better for NVIDIA cards. | Community (WiHerr) |
| 4 | CPU Speed Fix | 1.2.0.2 | Fixes timing issues on fast modern CPUs. Effectively the 1.2.0.2 patch. | Official (Papyrus) |
| 5 | Disconnect Fix | — | Fixes network disconnection issues during online races. | Official (Papyrus) |

**Note**: The GPLPS GPL Installer and the All-In-One Patch v2 bundle patches 1-5 together. Our installer applies them individually for granular control.

### Phase 2: Essential Community Patches

| # | Patch | Description | Source |
|---|-------|-------------|--------|
| 6 | Carsound Patch | Individual car engine sounds (Nigel Pattinson). Replaces generic sound with per-car audio. | [Nigel Pattinson](https://srmz.the-fastlane.co.uk/) |
| 7 | Bandwidth Patch | Increases visible cars in online races (Bart Westra). Required by many servers. | [Bart Westra](https://westrab.home.xs4all.nl/gpl.htm) |
| 8 | Pribluda | Enhanced HUD: tire temps, sector times, race positions, FPS display (DenF1). | [DenF1](https://srmz.the-fastlane.co.uk/) |

### Phase 3: Content Updates

| # | Patch | Description | Source |
|---|-------|-------------|--------|
| 9 | GPLEA Car Updates | Updated car graphics and textures for all 11 original cars. | GPLEA team |
| 10 | Track Updates | Graphics updates for all 11 original tracks from various authors. | Multiple authors (see credits) |
| 11 | Teamfix + Team Badges | Correct team assignments and team logo graphics. | Nigel Pattinson, Ian Barrett |
| 12 | BAPOM Track Programs | Updated program covers for each track. | John Bradley |

### Phase 4: Performance & Compatibility

| # | Patch | Description | Source |
|---|-------|-------------|--------|
| 13 | 4 GB Patch | Removes Windows memory limit for GPL executable. Prevents CTD on large mods. | Community |
| 14 | GPL 60 FPS Patch | Unlocks framerate from original 30fps cap. Multiple versions for different mods. | Community (brr) |
| 15 | GPL Slipstream Patch v3.1 | Restores and equalizes draft physics across all mods. | Community |

### Phase 5: The Big One

| # | Patch | Description | Source |
|---|-------|-------------|--------|
| 16 | 67 Patch v1.3 (GPL 1.3 Community Patch) | The definitive community patch. Adds long track support (Targa Florio, Isle of Man), mod-specific graphics (m67, s67, t67, 367 prefixes), 1024-track support, new layout menus, mod-specific INI files. | [GPLRACER](https://srmz.the-fastlane.co.uk/viewtopic.php?t=2629) |

**Critical**: The 67 Patch v1.3 requires GEM+ v2.5.32 or higher. The installer must ensure GEM+ is updated before applying this patch.

## Patch File Details

### Papyrus 1.2.0.1

- **Download**: Various sources (language-specific)
- **Files Modified**: `gpl.exe`, various DLLs
- **Applies To**: Base installation only
- **Language Variants**: US, UK, GER, FRA, ITA, SPA

### Carsound Patch

- **Download**: Included in GPLPS Installer / All-In-One Patch
- **Files Modified**: `sounds/` directory, new sound files added
- **Applies To**: Base installation
- **Note**: Replaces the single generic engine sound with individual sounds per car

### Bandwidth Patch

- **Download**: https://westrab.home.xs4all.nl/gpl.htm
- **Files Modified**: `core.ini` (network settings), `gpl.exe`
- **Applies To**: Base installation
- **Note**: Required by many online racing servers. Increases `bcast_send_freq` and vehicle visibility.

### Pribluda

- **Download**: Community distribution
- **Files Modified**: `gpl.exe` (memory patch)
- **Applies To**: Base installation
- **Activation**: Via GEM+ options (`enablepribluda.XML`)

### GPLEA Car Updates

- **Download**: Included in GPLPS Installer
- **Files Modified**: `cars/` directory (all 11 car folders)
- **Applies To**: Base installation
- **Note**: Updated textures and 3D models for all original cars

### Track Updates

- **Download**: Various authors, included in GPLPS Installer
- **Files Modified**: `tracks/` directory (all 11 track folders)
- **Applies To**: Base installation
- **Authors**: Klas (Kyalami, Mosport, Nurburg, Rouen), Steffen W (Monza, Monaco, Zandvoort, Cortinas), Jackseller, Modif (Spa), Rock Lobster/Berca/Simon Stobbart/Jim Erickson (Watkins Glen)

### 4 GB Patch

- **Download**: Community tools
- **Files Modified**: `gpl.exe` (PE header patch)
- **Applies To**: Any GPL executable
- **Note**: Changes the Large Address Aware flag in the PE header. Essential for mods that use large texture sets.

### 60 FPS Patch

- **Download**: Community distribution
- **Files Modified**: `gpl.exe` (memory patch)
- **Applies To**: Base installation and mod executables
- **Variants**: `60fpsv2newmod` for 67 Patch v1.3 compatible mods
- **Activation**: Via GEM+ options

### 67 Patch v1.3

- **Download**: http://download.bcsims.com/gpl/mods/67/GPL_67_PATCH.zip
- **Files Modified**: Extensive — adds new files, modifies existing
- **Applies To**: After all other patches and GEM+ update
- **New Features**:
  - Long track support (>65535 units)
  - 1024 track support
  - Mod-specific graphics prefixes (m67, s67, t67, 367)
  - Mod-specific INI files (drvc67.ini, track67.ini)
  - New layout menus (mainmc67.lyt, etc.)
  - Mod-specific program covers (page067.pbf)
  - GEM+ v2.5.32 update included
- **Installation Steps**:
  1. Install GEM+ v2.5.32 update (included)
  2. Run 67 Patch installer
  3. Delete `gplc67.exe` from GPL folder
  4. Launch GEM+ to regenerate patched executable

## Patch Dependencies

```
Papyrus 1.2.0.1
    └──▶ Direct3D Patch
            └──▶ OpenGL Patch
                    └──▶ CPU Speed Fix (1.2.0.2)
                            └──▶ Disconnect Fix
                                    └──▶ Carsound Patch
                                            └──▶ Bandwidth Patch
                                                    └──▶ Pribluda
                                                            └──▶ GPLEA Cars
                                                                    └──▶ Track Updates
                                                                            └──▶ Teamfix
                                                                                    └──▶ BAPOM Programs
                                                                                            └──▶ 4 GB Patch
                                                                                                    └──▶ 60 FPS
                                                                                                            └──▶ Slipstream
                                                                                                                    └──▶ 67 Patch v1.3
```

## Rollback Strategy

For each patch, the installer:

1. **Downloads** the archive and checks its SHA-256
2. **Backs up** the files it will replace to `repository/backups/<patch_id>/`, with a journal of
   the files and folders it will add
3. **Applies** the patch
4. **Records** it in `gpl-pitlane.toml`
5. **On failure**: restores replaced files, removes added ones and reports the error

A patch interrupted half way is undone the next time it is applied.

## Future Patches

The patch list will evolve as the community releases new updates. The installer should support:

- **Remote patch manifest**: A TOML file hosted online listing latest patch versions
- **Incremental updates**: Only apply patches not yet installed
- **Patch conflict detection**: Warn if a patch is incompatible with installed mods
