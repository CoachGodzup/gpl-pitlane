# Running GPL on Linux — Compatibility Guide

> **Scope**: How to run Grand Prix Legends on Linux via Wine and Proton.
> Verified against community reports as of 2025-09. For Steam Deck-specific
> tuning (resolution, TDP, battery), see `docs/steam-deck.md`.

## 1. Overview

GPL is a 1998 Win32 game (Direct3D / OpenGL / software rasterizer). It has
no native Linux build. The community runs it through **Wine** (not an
emulator — a compatibility layer) and **Proton** (Valve/CodeWeavers' Wine
fork used by Steam). WineHQ rates GPL 1.2.0.1 as **Gold** (Wine 4.2-staging)
and historically Platinum on 1.5.12 when patched correctly.

Two installation routes both work:

1. **Copy** an already-working Windows `C:\Sierra\GPL` folder into the Wine prefix.
2. **Fresh install** from the original ISO via the GPLPS Installer
   (Beta 1.08, http://gplps.org/) or the All-In-One Patch through Wine.

`gpl-pitlane-core` must stay platform-agnostic — see `docs/architecture.md`.
All Linux/Wine handling lives behind `#[cfg(target_os = "linux")]` or in the
`linux-compat` subagent (`.opencode/agents/linux-compat.md`).

## 2. Requirements

### 2.1 Packages

From `D10221/grand-prix-legends-installer` and `GPL-on-Linux Rev01`:

```
bash wget wine shasum udisksctl file grep innoextract xdg-open
```

- `innoextract` — https://constexpr.org/innoextract — extracts Inno Setup
  installers without running them (useful for GPLPS installer).
- On Debian/Ubuntu derivatives: `sudo apt install wine innoextract`

### 2.2 Wine Versions — Tested Matrix

| Wine       | GPL result | Notes |
|------------|------------|-------|
| **6.0.3** (repack) | **Good** | Recommended for FFB via `event` device. Long-stable baseline. |
| **9.0** (~repack)  | **Good** | Stable on ZorinOS 17.3 and Linux Mint 22.2. Both 6.0.3 and 9.0 tested extensively. |
| **8.0**    | **Broken** | Starts but exits to 640x480 VGA, Replay Analyzer shows black window. |
| **10.x** (up to 10.14) | **Unknown** | Exists in current distros but not fully tested for GPL. Newer ≠ better for this 1998 engine. |
| **Proton (GE-Proton-9.27)** | Good with DXVK | Works; dxwrapper + dxvk reported with RTX 3090 (see dxwrapper#512). May affect old fonts. |

**Rule**: Pin Wine. Do not auto-upgrade. On ZorinOS/Mint, install as a
"package" so updates are ignored. Remove old version first (`apt remove`
or Software manager) before switching.

Source: Kleinfeld, *GPL on Linux Rev01* (2025-09-11),
https://www.gpl-geli.de/wp-content/uploads/2025/09/GPL-on-Linux-Rev01-2025-09-11.pdf

## 3. Wine Prefix Setup

```
winecfg
```

On first run this creates `~/.wine/`:

```
~/.wine/
├── drive_c/          # == C:\  — put GPL here as C:\Sierra\GPL
│   └── Sierra/GPL/
│       ├── gpl.exe
│       ├── gplc67.exe
│       └── ...
├── dosdevices/       # ignore
└── ...
```

Custom prefixes are common (e.g., `~/.local/share/GPL/pfx` per `gplnx`):

```bash
WINEPREFIX=~/.local/share/GPL/pfx winecfg
WINEPREFIX=~/.local/share/GPL/pfx wine 'c:\Sierra\GPL\gpl.exe'
```

Show hidden files in the file manager (`Ctrl+h`) to see `.wine`.
Each prefix maps `drive_c` → `C:` — so when any installer asks for the GPL
directory, enter `C:\Sierra\GPL`.

## 4. Installation

### 4.1 Option A — Copy from Windows (fastest)

```bash
# Example: existing Windows disk mounted at /media/win
cp -a /media/win/Sierra/GPL ~/.wine/drive_c/Sierra/GPL
# or for custom prefix
cp -a /media/win/Sierra/GPL ~/.local/share/GPL/pfx/drive_c/Sierra/GPL
```

This avoids running the old 16-bit `setup.exe` under Wine altogether.

### 4.2 Option B — Fresh Install via Wine

```bash
WINEPREFIX=~/.wine wine /path/to/GPLPS_Installer_beta108.exe
# or with innoextract (no Wine exec needed for extraction):
innoextract /path/to/GPLPS_Installer_beta108.exe -d /tmp/gpl_extract
```

Then apply patches in strict order (see `docs/patches.md` and
`patch-manifest.toml`): Papyrus 1.2.0.1 → Direct3D → OpenGL → CPU Speed Fix
(→ 1.2.0.2) → Disconnect Fix → Carsound → Bandwidth → Pribluda → GPLEA →
Track Updates → Teamfix → BAPOM → 4GB → 60fps → Slipstream → 67 Patch v1.3.

The **All-In-One Patch v2** installs 1.2.0.1 + D3D + OpenGL + CPU fix +
Disconnect Fix + `core.ini` in correct order and sets D3D as default —
convenient on Linux.

Helper script that automates prefix + ISO mount + installer download:

- https://github.com/D10221/grand-prix-legends-installer (`gplnx`)
  ```bash
  ./gplnx install              # GPL + GEM+
  ./gplnx install gpl          # GPL only
  GPL_HOME="$HOME/games/GPL" CACHE=~/Downloads ./gplnx install
  ./gplnx start gpl            # == WINEPREFIX=~/.local/share/GPL/pfx wine 'c:\Sierra\GPL\gpl.exe'
  ./gplnx start gplc67
  ./gplnx start gem            # GEM+
  ```

## 5. Graphics — Rasterizer

Configure in the GPL directory:

- `app.ini` → `lastRasterizerDLL = rastogl.dll`
- Options: `rastogl.dll` (OpenGL), `rastd3d.dll` (Direct3D), `rastoGlV2.dll` / `rastoD3dV2.dll` (replacement V2)

| Rasterizer | Wine behaviour | Known issues |
|------------|---------------|--------------|
| **OpenGL** (`rastogl.dll`) | Historically most stable under Wine | Sky polygon lines on some drivers |
| **D3D** (`rastd3d.dll`) | Works; improved with modern Wine/DXVK | Polygon drops on grid, text corruption, small viewport with old NVIDIA drivers |
| **V2** (GPLWorld replacement) | Fixes the above D3D/OGL bugs; requires updated GPU drivers | No windowed mode; **incompatible with Pribluda**. Disable triple buffering on NVIDIA for OpenGL V2. |

Recommendation: Start with `rastogl.dll`. Try `rastd3dV2` / `rastoGlV2` if
you need recent NVIDIA fixes or run newer mods/tracks that require V2.
Document the chosen rasterizer in `gpl-pitlane.toml` / GEM+ Options.

See: http://www.jamesonline.net/gpl/linuxwinegpl.php (Linux+Wine guide),
https://www.gplworld.de/en/grand-prix-legends/gpl-patches (V2 rasterizers).

## 6. CPU and GPU Clock

GPL calibrates timing **once on startup** and uses that value for physics
and framerate. Variable clocks break calibration (the classic
`divide by zero in 32-bit code (0x004dec45)` crash on Wine 1.7.14+).

- **CPU**: Set governor to `performance` (fixed frequency).
  The 1.2.0.2 CPU Speed Fix patch is mandatory for >1.7 GHz machines
  (included in All-In-One). On multi-core, also pin the process:

  ```bash
  taskset -c 0 wine 'c:\Sierra\GPL\gpl.exe'
  # Full example with prefix:
  taskset -c 0 WINEPREFIX=~/.wine wine 'c:\Sierra\GPL\gpl.exe'
  ```

  Without `taskset`, races between cores cause random freezes/crashes.
  Source: http://www.jamesonline.net/gpl/linuxwinegpl.php

- **GPU**: Fix clocks.
  - NVIDIA — open `nvidia-settings` → PowerMizer tab, wait for GPU to boost,
    then disable the check timer (per-session workaround). Persistent fix:
    set `Prefer Maximum Performance` in `nvidia-settings` or via `nvidia-smi`.
  - AMD — `corectrl` (https://gitlab.com/corectrl/corectrl) to lock clocks.
    Note: `openGLV2` may not work on AMD (old fonts unsupported); `DirectXV2`
    is preferred with radeon.

## 7. Sound and General Wine Settings

In `winecfg`, set audio to **ALSA** (or OSS on older systems). In GPL/GEM+:

- Max sounds: **3–4** (higher crashes GPL under Wine)
- Disable **Dynamic Lighting**
- Do not use full graphics on low-spec machines
- `gpl.exe` must be launched with `WINEPREFIX` set — bare `wine gpl.exe`
  without the env var fails (WineHQ tip)

Optional: native `dsound.dll` override in `winecfg` → Libraries → `dsound` → native.

## 8. GEM+ and Mods

GEM+ 2.5.0.32 (`GEMPackage_2.5.0.32.exe`) works via Wine
(http://gem.grandprixlegends.info/downloads.html):

```bash
# Inside prefix
wine 'c:\Sierra\GPL\GEMPackage_2.5.0.32.exe'
# Let it create desktop icons; ensure path resolves to C:\Sierra\GPL
```

Post-install fixups (required for online play):

```bash
# 1. Delete stale GEM.ini
rm ~/.wine/drive_c/users/Public/Documents/GEM+/GEM.ini

# 2. Update iGOR IP
# Edit ~/.wine/drive_c/GPLSecrets/iGOR/igor.ini  — set IP to igor.gaiztor.com

# 3. Copy GEM+ options (60fps etc.) from a known-good Windows install
cp -a /path/to/windows/GEM+/Options/* ~/.wine/drive_c/GPLSecrets/GEM+/Options/

# 4. Launch
wine 'c:\GPLSecrets\GEM+\GEMP2.exe'
# GEM+ then patches EXEs (gplc67.exe, gplc65.exe, ...) and launches with correct season
```

Verify: `wine 'c:\Sierra\GPL\gplc67.exe'` should run standalone before
going through GEM+. If text is fuzzy/missing: GPU driver not installed
(`nvidia-driver-530` on Mint was the known fix in SRMZ reports).

See: https://srmz.the-fastlane.co.uk/viewtopic.php?t=509 (Linux Mint how-to)

## 9. Force Feedback (Wheels)

**Regression in Wine 7+.** Wine replaced the legacy `js`/`evdev` backends with a
new HID/winebus.sys stack. The new backend only exposes `ConstantForce` to GPL;
`Spring`, `Friction`, `Damper`, `Periodic`, `PavementGroove` fail with
`REGDB_E_CLASSNOTREG`. Result: FFB test in `wine control` works, but GPL has
**no FFB**.

| Wine   | GPL FFB |
|--------|---------|
| 6.0.3 / 6.01 | **Yes** — full FFB via `event` device |
| 7.x, 8.x, 9.x, 10.x | **Broken** — only constant force (unless patched) |

**Workaround on Wine 6.0.3**:

```bash
wine control   # → Game Controllers
# You will see G27 (js) and G27 (event) — disable the (js) device, keep (event) active.
# Test with: jscal -c /dev/input/js0
```

Tools for full FFB on Linux:

- **oversteer** — Logitech/Fanatec profiles: https://github.com/berarma/oversteer
- **hid-tmff2** — Thrustmaster T300/others: https://github.com/Kimplul/hid-tmff2
- **ffbtools / ffbwrap** — `ffbwrap --update-fix` for dropouts (G29 lockups):
  https://github.com/berarma/ffbtools

Bug tracker: https://forum.winehq.org/viewtopic.php?t=36383
(`No more FFB in old GPL game - wine7`).

Recommendation: Keep a Wine 6.0.3 prefix dedicated to GPL if you need FFB.
Pin that prefix (install as package) so system updates don't upgrade it.

## 10. Proton (Steam / Steam Deck)

Proton is Wine + DXVK + Steam integration. Same issues/versions apply:

- Pin Proton version per game: Steam → GPL → Properties → Compatibility →
  Force use of `Proton 8` / `GE-Proton-9.27` etc. Test pinned versions before
  updating.
- Use `PROTON_LOG=1` or `STEAM_COMPAT_DATA_PATH` for debugging if launching
  as a non-Steam game.
- For GPL added as a non-Steam shortcut, the launch options are equivalent to:
  `taskset -c 0 %command%` (may need `gamemoderun` integration on Deck).

See `docs/steam-deck.md` for Deck-specific TDP/battery/resolution tuning.

## 11. Typical Launch Commands

```bash
# Base game
WINEPREFIX=~/.wine taskset -c 0 wine 'c:\Sierra\GPL\gpl.exe'

# 67 mod via GEM+-patched EXE
WINEPREFIX=~/.wine taskset -c 0 wine 'c:\Sierra\GPL\gplc67.exe'

# GEM+
WINEPREFIX=~/.wine wine 'c:\GPLSecrets\GEM+\GEMP2.exe'

# With custom gplnx prefix
WINEPREFIX=~/.local/share/GPL/pfx taskset -c 0 wine 'c:\Sierra\GPL\gpl.exe'
./gplnx start gpl          # wrapper
./gplnx start gplc67
./gplnx start gem

# Debug
WINEDEBUG=+d3d wine 'c:\Sierra\GPL\gpl.exe' 2>&1 | tee gpl-wine.log
```

If the desktop is stuck at 640x480 after exit:
`Ctrl+Alt+Del` → log out → log in restores resolution. Then switch to
Wine 6.0.3 or 9.0 permanently.

## 12. Troubleshooting

| Symptom | Cause | Fix |
|---------|-------|-----|
| `divide by zero` on launch | CPU scaling | Enable CPU Speed Fix patch + `performance` governor + `taskset -c 0` |
| Black guards/banquets | D3D rasterizer bug under dxwrapper/dxvk | Switch to V2 rasterizer or OpenGL |
| Fuzzy/missing text | Missing GPU driver | Install NVIDIA 530 (Mint) / proper AMD driver; try V2 rasterizer |
| Desktop stuck 640x480 after GPL | Wrong Wine version | Use 6.0.3 or 9.0; logout restores |
| No sound / crash on many sounds | Sound count | Set sounds to 3-4, ALSA, disable dynamic lighting |
| `papycpu2.sys` missing error | Expected | Ignore — non-Windows driver |
| `Error 5 access denied` in GEM installer | Wine drive letter confusion | Copy GPL folder into `drive_c`, point GEM to `C:\Sierra\GPL` (not `C:\GPL` or `Z:\...`) |
| No FFB (wheel centers hard right) | Wine 7+ HID regression | Downgrade to Wine 6.0.3; disable `js` device, keep `event`; install hid-tmff2/oversteer |
| iGOR no server list | Old IP | Edit `igor.ini` → `igor.gaiztor.com` |
| GEM+ can't find GPL path | Wine dosdevices mapping | Browse `Y:`/`Z:`/`K:` drives in picker, or ensure GPL is under `drive_c` |

## 13. Recommended Distros for GPL

From Rev01 and SRMZ community (beginner-friendly, similar to Windows):

- **ZorinOS 17.3 Core** — Gnome desktop resembling Win10, stable, Wine 9.0 + 6.0 in Software store. Recommended for switchers.
- **Linux Mint 21.1+ / 22.2 Cinnamon** — Very configurable, Wine 9.0 standard, long track record with GPL (used for online league racing).
- **Linux Lite** — lightweight alternative (also reported good).

All three expose `.wine` under `$HOME` and have `winecfg`/`wine control` in
the application menu / terminal.

## 14. Sources

- Kleinfeld, Albrecht — *GPL on Linux Rev01* (2025-09-11)
  https://www.gpl-geli.de/wp-content/uploads/2025/09/GPL-on-Linux-Rev01-2025-09-11.pdf
- James — *How to run GPL in Wine* — http://www.jamesonline.net/gpl/linuxwinegpl.php
- SRMZ — *GPL on Linux Mint Cinnamon how-to* — https://srmz.the-fastlane.co.uk/viewtopic.php?t=509
- `gplnx` — https://github.com/D10221/grand-prix-legends-installer
- WineHQ — GPL 1.2.0.1 — https://appdb.winehq.org/objectManager.php?sClass=version&iId=1080
- GPLWorld — Patches & V2 rasterizers — https://www.gplworld.de/en/grand-prix-legends/gpl-patches
- Wine forum — FFB regression — https://forum.winehq.org/viewtopic.php?t=36383
- hid-tmff2 — https://github.com/Kimplul/hid-tmff2
- oversteer — https://github.com/berarma/oversteer
- ffbtools — https://github.com/berarma/ffbtools
- dxwrapper#512 — https://github.com/elishacloud/dxwrapper/issues/512
