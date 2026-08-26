# macOS & Apple Silicon — Compatibility and Feasibility

> **Question**: Can GPL Pitlane bring GPL to Apple Silicon Macs, given that
> **Rosetta 2 will end soon**? **Answer**: Yes, but with a deadline and a
> migration. Through **macOS 27 (Sep 2026–Sep 2027) it is feasible today via
> CrossOver/Wine + Rosetta**. After **macOS 28 (Fall 2027) general Rosetta is
> removed** — only a narrow "older games" exception remains — so the durable
> path is **native ARM64 Wine + FEX emulation without Rosetta**, which is in
> Preview now and targets GA **early 2027**.
>
> > **⚠️ Important — GPL itself, not the installer**: Grand Prix Legends is a
> > **1998 Windows 98 32-bit x86 game** (`gpl.exe`, `papycpu2.sys`,
> > `rastd3d.dll`/`rastogl.dll` DX6/OGL 1.x). It has no source, no ARM port and
> > will **never run natively on Apple Silicon**. Every macOS path is
> > **emulation** (`gpl.exe` → Wine Win32 API → x86→ARM CPU translation →
> > Metal). **Pitlane's macOS support is therefore best-effort via an
> > external Wine/CrossOver bottle** — Pitlane only extracts the ISO, applies
> > patches (`docs/patches.md`) and configures GEM+. Game launch, graphics and
> > wheel depend on the user's Wine/runtime and on Apple's Rosetta/FEX
> > lifecycle, not on Pitlane. See `§5` for the support matrix we will publish
> > to users.
>
> For Linux/Steam Deck, see `docs/linux.md` and `docs/steam-deck.md`.
> Agent: `.opencode/agents/apple-silicon.md`.

## 1. Rosetta 2 — The Clock

| Milestone | Date | What happens to Intel/Rosetta apps |
|-----------|------|-------------------------------------|
| **M1 launch** | Nov 2020 | Rosetta 2 introduced — translates x86_64 → ARM64 at install/launch. |
| **macOS 26 Tahoe** | Sep 2025 | **Last macOS for Intel Macs.** Still full Rosetta on Apple Silicon. Security updates for Intel Macs until ~Sep 2029. |
| **macOS 26.4–26.5** | Feb–May 2026 | First user-visible warnings: `Support ending for Intel-based apps. This version of "[App]" will not open in a future release of macOS.` on every Intel launch. |
| **macOS 27 Golden Gate** | Sep 2026 (beta since WWDC Jun 2026) | **Apple-silicon-only.** **Last OS with general Rosetta.** On upgrade, Rosetta is *automatically uninstalled* and must be reinstalled on next Intel launch. Final full-Rosetta release. |
| **macOS 28 Dumbarton** | Fall 2027 | **General Rosetta removed.** Only a *subset* kept for *certain older unmaintained gaming titles that rely on Intel-based frameworks* + Intel binaries inside **Linux VMs**. All other `Application (Intel)` binaries fail. Finder → Get Info → `Kind: Application (Intel)` = broken. `Universal` / `Apple silicon` = OK. |
| **~Sep 2029** | 2029 | Security updates for macOS 26 Tahoe / Intel Macs end. |

Sources: Apple Support 102527 (2026-02-16); MacRumors 2026-06-10 *Golden Gate is the last to support Intel apps*; TechRepublic 2026-06-04; AppleInsider 2026-06-12; Six Colors 2026-08-01; Macworld 2026-02-18.

**What this means for GPL**: GPL is a **32-bit x86 Windows** game (`gpl.exe`, `gplps` installer, GEM+). On macOS it never runs natively — it runs through an **x86 Wine stack translated by Rosetta**. After macOS 28, Rosetta-translated x86 Wine itself is an `Application (Intel)` and would not launch under general rules. Apple *does* say a gaming-subset will survive, which **could** include a 1998 title like GPL, but the list is undisclosed, decided by Apple, and not a guarantee to build a product on. Plan for the post-Rosetta path.

## 2. How GPL Runs on macOS Today (Rosetta era — feasible)

### 2.1 Stack

```
GPL (x86 Win32) → Wine/CrossOver (x86_64, translated by Rosetta) → MoltenVK → Metal → Apple Silicon
```

- **Wine** is a compatibility layer (not emulator). On macOS, x86_64 Wine
  itself is built for Intel and therefore *requires* Rosetta to run at all
  (until the native ARM64 builds below).
- **CrossOver 26** (Wine 11.0, 6,000+ changes, D3DMetal 3.0, DXMT 0.72,
  Wine Mono 10.4.1, vkd3d 1.18) is the polished product. GPL is rated
  **Limited Functionality** on Mac (last tested 10.0.1) vs **Gold/Platinum**
  on Linux — same engine, thinner macOS testing. Still works for many
  (reported on M2 via Parallels, on Intel Mac via Wine, on Monterey 12.3.1
  via `gplnx`).
- **Wrappers that package Wine for macOS** — all still Rosetta-bound today:
  - **Game Porting Toolkit** (Apple, 2.1 → 3.0 → 4, 2023–2025) — evaluation
    env + D3DMetal; basis for CrossOver. Community installable via Homebrew
    (`Gcenx/macOS_Wine_builds`).
  - **Scotch** (native macOS app, Wine Staging 11.6 + Gcenx, DXVK 1.10.3/DXMT
    0.74/D3DMetal 3.0/Mesa Zink 24.3.4, targets macOS 26 Tahoe + Apple Silicon,
    prompts to install Rosetta if missing).
  - **Mac Wine Launcher** (Sikarugir Wine 10 gaming engine, AX/AVX advertise,
    switchable AA Auto/D3DMetal/DXMT/DXVK/D9VK/WineD3D, bottles with Retina
    scaling; macOS 14+, Rosetta required for x86 runtime).
- **`gplnx`** — the community shell installer that also handles macOS
  (`brew install bash` on Mac) — creates a prefix at `~/.local/share/GPL/pfx`
  and drives an innoextract/wine flow. Tested on macOS Monterey 12.3.1.

### 2.2 What works — shared with Linux

Patches must follow the same strict order (`docs/patches.md`):
All-In-One v2 → 1.2.0.x chain, Direct3D/OpenGL rasterizers, CPU Speed Fix
(1.2.0.2, mandatory for >1.7 GHz), Disconnect Fix, then Carsound/Bandwidth/
Pribluda/GPLEA/Track/Teamfix/BAPOM/4GB/60fps/Slipstream/67 Patch v1.3.

Graphics pick at `app.ini`:
`lastRasterizerDLL = rastogl.dll` (OpenGL) vs `rastd3d.dll` vs V2
(`rasterV2`). On macOS, both go through Metal via MoltenVK/D3DMetal/DXMT.
V2 fixes grid polygon drops / text corruption but is **incompatible with
Pribluda** and has no windowed mode — true on both platforms.

GEM+ 2.5.0.32 installs under Wine (same prefix layout as Linux:
`~/.wine/drive_c/Sierra/GPL` or custom prefix). Post-install fixups identical
to `docs/linux.md:8`: delete `GEM.ini`, set `igor.ini` → `igor.gaiztor.com`,
copy `Options/`.

### 2.3 macOS specifics / caveats

- **Catalina+ removed 32-bit** app support — but GPL runs through Wine's WoW64
  inside a 64-bit bottle, so it still runs. CrossOver 27 (2027) will **drop
  32-bit bottles entirely** — 32-bit apps must run in a 64-bit bottle
  (which GPL already does).
- **CPU timing** — same `taskset -c 0`/fixed-clock caveats as Linux for the
  physics calibration (`divide by zero`) — but `taskset` is Linux-only; on
  macOS pinning is less critical since Rosetta/FEX already serialise, yet the
  CPU Speed Fix patch remains mandatory.
- **Input/FFB** — biggest unknown on macOS. On Linux, FFB needs Wine 6.0.3
  `event` device; `oversteer`/`hid-tmff2` cover Logitech/Thrustmaster. On
  macOS those tools do not exist; macOS has minimal wheel APIs (expects games
  to handle controllers). Empirically, **wheel passthrough to Wine on macOS
  is limited**, while USB passthrough to Parallels x86 VMs is **unsupported**.
  Budget for keyboard/controller testing; wheels need per-model validation.
- **File locations** — `winecfg` creates `~/.wine/drive_c/` just like Linux
  (`C:\Sierra\GPL`). In wrappers the prefix is inside the bottle. Show hidden
  files (`Cmd+Shift+.`) in Finder to inspect.

**Verdict for macOS 26–27**: Feasible but **best-effort**. Pitlane can
reliably install and patch GPL (ISO → patches → GEM+) — that part is
platform-agnostic. *Running* `gpl.exe` is **outside Pitlane's control**: it
requires the user to provide a **Rosetta-translated x86 Wine/CrossOver
bottle**. Expect the `Support ending for Intel-based apps` banner on 26.4+.
Pitlane will document the pinned runtime and Rosetta prerequisite, but will
not bundle or guarantee the game runtime.

## 3. After Rosetta — The Native ARM64 Path (Preview today, GA before cutoff)

Apple and CodeWeavers have been building the replacement for two years. It is
**not** hypothetical — Preview builds exist — but it is **not yet stable**.

### 3.1 Pieces Apple shipped (macOS 26.4–26.5)

Wine-Devel announcement by Brendan Shanks (2026-08-07) enumerates the exact
kernel/linker changes that make native ARM64 Wine possible:

| Problem | macOS default | Fix in 26.4/26.5 |
|---------|---------------|------------------|
| **x18 register** | Apple reserves x18 (cleared at will); Windows uses x18 for TEB → clash | **x18 custom ABI** mode threads can opt into (26.5). Fallback: link against older SDK (`-Wl,-platform_version,macos,11.0,11.0`) to suppress clearing. |
| **Page size** | macOS ARM64 = **16K** pages; Windows = **4K** | `posix_spawnattr_set_4k_page_size_np()` spawn attr → 4K process (26.5). |
| **PAGEZERO** | macOS enforces ≥4 GB PAGEZERO → blocks Wine mapping `USER_SHARED_DATA` at `0x7ffe0000` + sub-4 GB emulation | New `-Wl,-x86_64_layout_emulation` flag (26.4) to resize/remap PAGEZERO (recommend ~0x170000000 reservation). |
| **TSO** | Apple CPUs have TSO for fast x86 memory ordering | Per-thread `thread_set_x86_64_compat()` enables TSO (26.5); not inherited. |
| **Entitlements** | Above require restricted entitlements | `com.apple.developer.cross-architecture-support*` (paid/unmanaged variants, free accounts get unmanaged). Requires App ID + provisioning profile in `.app` bundle. Bypass by disabling SIP (not recommended). |

### 3.2 Pieces Wine/CodeWeavers shipped

- **Wine 8.0** (Jan 2023) — PE conversion + WoW64 thunks.
- **Wine 9.0** (Jan 2024) — native Windows **AArch64** + emulated **i386**.
- **CrossOver client** ARM64-native (May 2024).
- **Wine 10.0** (Jan 2025) — full **ARM64EC** support (EC = Emulation Compatible,
  mixes ARM + emulated x86_64) + **ARM64X** hybrid. Needs 4K pages (matches
  Apple's 26.5 work). Announced with 6,000+ changes.
- **FEX** (FEX-Emu) — the actual x86/x86-64 **emulator** plugged into Wine's
  `xtajit` slots (`libwow64fex.dll`, `libarm64ecfex.dll`). FEX-2501 ships
  `fex-emu-wine` package for WoW64+ARM64EC. Needs WOA-style thunks + CRT shims.
- **CrossOver Preview ARM64 (Linux)** — Nov 2025, FEX integration.
- **CrossOver Preview ARM64 (macOS)** — **July 31 2026**, custom FEX port to
  macOS, **universal** build (ARM64+Intel Wine), requires **macOS 26.5+**, includes
  **ARM64 DXMT**. **Known Preview limits**: *No D3DMetal, many game launchers
  broken, must create new bottles (no conversion)*. Next previews will iterate;
  **CrossOver 27 early 2027** is the planned stable ARM64 release.
- **Zero-Rosetta community runtimes**: `aaf2tbz/SharpWine` (Wine 11.12, GEM +
  Blink interpreter, paired DXMT 0.80, macOS 15+, ARM64-only host Mach-O,
  rejects translated processes) and `MetalSharp-Wine-Runtime` — proof that the
  4K/x18/PAGEZERO/TSO path is viable outside CodeWeavers.

### 3.3 What this means for GPL

GPL is ideal for this path: **DirectX ≤ 9, OpenGL, small 32-bit binary**,
light GPU — exactly the class FEX can handle with good performance (unlike
AAAs). Once ARM64 Wine + FEX + DXMT/D3DMetal is stable, GPL should run
without Rosetta at comparable speed to today, as **all new wrappers will
essentially be FEX hosts**.

**Risk**: Timing. CrossOver 27 GA (early 2027) must ship solid before
macOS 28 (Fall 2027) enforces the cutoff. CodeWeavers says explicitly:
*"Yes, CrossOver will still be alive and thriving even when Rosetta 2 is
largely discontinued with macOS 28"* — but GPL has not yet been validated
on that Preview. Any GPL Pitlane plan must include validation against the
Preview now, and a pinned fallback to macOS 27 if the GA slips.

## 4. Dead Ends — What Not To Use

### Parallels Desktop x86 Emulation

- **Available**: Parallels 20.2+ (Jan 2025) `proprietary emulation engine`,
  `Start using Emulator` UI.
- **Limits** (KB 130217; Ars/Toms): **really slow** (2–7 min Windows boot,
  `low responsiveness` — *close your app before opening another*), **1 vCPU**,
  8 GB RAM, **no USB passthrough** (no wheel), no Parallels hypervisor
  (Apple hypervisor only), no nested virt, no SSE 4.2 (blocks Windows 11
  24H2), 64-bit UEFI OSes only (Win10 21H2/22H2, Server 2022), Fedora
  **unstable**, memory doubled (4 GB guest → 8 GB host). GPL *could* boot
  but **not** race with a wheel or at acceptable latency. Do not use for play.

### Native ARM port

- No GPL source to recompile. ARM64EC only helps **Windows ARM binaries**;
  GPL will always be emulated x86. No path for a true `gpl` ARM binary.
  This is why macOS support can never be "native" — even a perfect Pitlane
  port still launches an emulated `gpl.exe`.

## 5. GPL Pitlane — What To Do (best-effort scope)

> **Scope**: Pitlane on macOS is an **installer/patcher only**. It does not
> ship GPL, does not ship Wine, and does not guarantee `gpl.exe` will launch
> — that depends on Apple's Rosetta/FEX and the user's bottle. User-facing
> copy must say: *"macOS support is best-effort via external CrossOver/Wine
> bottle; GPL is a Windows 98 game with no native macOS version."*

### 5.1 Installer (Rust/Tauri)

- **Core is already safe**: `gpl-pitlane-core` is platform-agnostic, no
  Windows APIs. Keep all macOS glue behind `#[cfg(target_os = "macos")]`.
  Pitlane's job ends at `repository/` + `gpl-pitlane.toml` + GEM+ config;
  launch is `open -a Wine` / `cxbottle` delegated to the external runtime.
- **Build**: Ship a **universal** Tauri binary so the installer itself never
  needs Rosetta:

  ```bash
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  cargo tauri build --target universal-apple-darwin
  # → Mach-O universal (x86_64 + arm64), verified with: file / lipo -info
  ```

  Without this, an `x86_64` build would itself warn as `Application (Intel)`
  and break on macOS 28.

- **Do not bundle an Intel Wine runtime past 2027.** For macOS 26–27, bundle
  the pinned Intel/Universal wrapper (CrossOver/GPTK) and document the Rosetta
  prompt. For macOS 28+, require the future **ARM64+FEX** runtime (CrossOver
  27+ / successor), gate on `os >= 26.5` per the new APIs.

### 5.2 Recommended compatibility matrix to publish to users

> Copy for README/website: *"GPL is a 1998 Windows game. Pitlane on macOS
> installs and patches it; running it requires a separate Wine/CrossOver
> bottle. macOS support is best-effort."*

| macOS | GPL via | Pitlane | Status | Notes |
|-------|---------|---------|--------|-------|
| ≤15 Sequoia | CrossOver/scwp+Rosetta | installs/patches | Works | Historical. |
| **26 Tahoe** | **CrossOver 26 / Scotch + Rosetta** | **installs/patches** | **Recommended today (best-effort)** | Warns `Support ending` (26.4+) but runs. Game launch via external bottle. |
| **27 Golden Gate** | **Same** (reinstall Rosetta) | **installs/patches** | **Last full-Rosetta release** | Advise users to stay here if they need proven stability. |
| **28 Dumbarton** | **CrossOver 27 ARM64+FEX (no Rosetta)** | **installs/patches** | **Planned / Preview now** | Requires macOS 26.5+ APIs + entitlements. Validate GPL against Preview ASAP. *Do not* promise the "older games" exception covers GPL. |
| Parallels x86 VM on any | — | — | **Not supported** | Too slow + no wheel. |

### 5.3 Checklist before claiming "macOS support"

- [ ] Test GPL (base + 67 Patch v1.3 + mods) on **CrossOver 26 + macOS 26.5**
  (Intel via Rosetta) — captures the 26.4+ warning, confirms 1.2.0.2 timing fix
  on Apple Silicon.
- [ ] Test on **CrossOver Preview ARM64 (arm64)** on macOS 26.5 — fresh bottle,
  `lastRasterizerDLL` both `rastogl` and V2, GEM+ OPTIONS `60FPSv2.xml`.
  File bugs with CodeWeavers if `Limited` regresses.
- [ ] Wheel: test at minimum one Logitech G29 + one Thrustmaster via Metal,
  document FFB reality (expect weaker than Linux — no `hid-tmff2`).
- [ ] Track `CrossOver 27 GA` milestone; switch minimum from Rosetta to
  `FEX` when GA + GPL regression passes.
- [ ] Ship Tauri `universal-apple-darwin` and set `LSRequiresNativeExecution`
  only after ARM64 validation.

## 6. Feasibility Verdict — GPL is the constraint, not Pitlane

| Question | Answer |
|---------|--------|
| **Is the limitation Pitlane?** | **No.** `gpl-pitlane-core` is platform-agnostic; Pitlane builds as `universal-apple-darwin` and only copies/patches files. |
| **Is the limitation GPL itself?** | **Yes.** `gpl.exe` is **Windows 98 32-bit x86** with 1998 rasterizers. It will never be native on Apple Silicon; every macOS run is CPU+API emulation. Compatibility is set by Apple (Rosetta) and Wine/FEX, not by Pitlane. |
| **Feasible today (2026)?** | **Yes (best-effort) — through macOS 27.** Rosetta still ships; CrossOver/Whisky/GPTK run GPL at Limited→Gold depending on rasterizer. Pitlane installs/patches reliably; game launch requires the external bottle. |
| **Feasible after macOS 28 (Fall 2027) without action?** | **No** — general Rosetta removed; the undisclosed "older games" exception is not a product strategy. |
| **Feasible after macOS 28 with action?** | **Yes, conditionally** — via **native ARM64 Wine + FEX** (no Rosetta). Preview exists, Apple shipped primitives (26.5), CodeWeavers commits GA early 2027. Window is tight (~9 months) but credible; GPL's small DX9/OGL footprint is favourable for FEX. |
| **Recommended investment** | **Low for Pitlane, Medium for validation.** Keep macOS as **best-effort installer only** (cheap): support 26–27 now via Rosetta, validate ARM64+FEX early so 28 does not strand users. Do not invest in Parallels x86 VM. Tauri universal build is mandatory. Ship with disclaimer that *running* GPL is external. |
| **Single biggest risk** | The game itself: 32-bit WoW64 parity + no D3DMetal in Preview + no macOS wheel FFB stack (`hid-tmff2` is Linux-only). Early per-wheel testing is essential; keyboard/controller is the only guaranteed input. |

## 7. Sources

- Apple — Rosetta lifecycle (support.apple.com/en-us/102527, 2026-02-16):
  full through macOS 27, subset for older games + Linux-VM Intel binaries beyond.
- WWDC 2025/2026 → MacRumors 2026-06-10; TechRepublic 2026-06-04;
  AppleInsider 2026-06-12; Six Colors 2026-08-01; Macworld 2026-02-18;
  Liliputing 2026-06-11; MacRumors 2026-02-16 (26.4 warnings).
- CodeWeavers — CrossOver 26 (Wine 11.0/D3DMetal 3.0), ARM64 Preview
  2026-07-31 (*FEX macOS, no D3DMetal yet, needs 26.5, broken launchers*),
  CrossOver 27 notes 2026-06-11 (*Sonoma+ only, Apple Silicon only, no 32-bit
  bottles — 32-bit apps in 64-bit bottles OK, early 2027 GA*).
- Wine-Devel 2026-08-07 Brendan Shanks — macOS ARM64 enablement
  (x18 ABI, 4K-page spawn, PAGEZERO, TSO, entitlements).
- Wine 10.0 — ARM64EC/ARM64X (Ars 2025-01-22); FEX-2501, wiki `ARM64EC`.
- GPTK 3.0/4, Scotch (Wine Staging 11.6 + Gcenx + DXVK/DXMT/D3DMetal/Zink,
  requires Rosetta), Mac Wine Launcher (Wine 10, Rosetta AVX).
- Parallels KB 130217 + 20.2 blog + Ars/The Verge/Toms (2025-01) — 1 vCPU,
  2–7 min boot, no USB, no SSE4.2, double RAM, hidden UI.
- CodeWeavers compat — GPL *Limited* on Mac 10.0.1
  https://www.codeweavers.com/compatibility/crossover/grand-prix-legends
- gplnx — macOS listed (Monterey 12.3.1), `brew install bash`.
- Tauri docs — `aarch64-apple-darwin` / `x86_64-apple-darwin` /
  `universal-apple-darwin` via `lipo`.
- Community — `aaf2tbz/SharpWine` / `MetalSharp-Wine-Runtime` (native ARM64
  Wine without Rosetta proofs).

