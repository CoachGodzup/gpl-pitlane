# Steam Deck Optimization Guide — Grand Prix Legends

> **Target hardware**: Steam Deck LCD (40 Wh) and OLED (50 Wh), AMD Van Gogh APU
> (Zen 2 + RDNA 2). **Native panel**: 1280×800 (16:10), 60 Hz (LCD) / 90 Hz (OLED),
> cTDP 4–15 W. **OS**: SteamOS 3.x (Arch) + Proton (Wine).
> GPL is a 1998 Light-3D game — it needs far less than a modern AAA.
> For generic Linux/Wine setup, see `docs/linux.md`.

## 1. Why GPL Is Special on Deck

- GPL is CPU-timing-sensitive (calibrates once at launch) and uses fixed
  Direct3D/OpenGL rasterizers — not a modern scalable engine.
- The **60fps patch** (ship via GEM+) decouples physics from the original
  36 fps cap; without it GPL is locked to ~36 fps regardless of Deck settings.
- GEM+ seasons, 67 Patch v1.3, and per-mod EXEs (`gplc67.exe` etc.) are mandatory
  for mods — launch through GEM+ or directly with the mod EXE (see `docs/linux.md`).
- Panel vs game aspect: Deck 16:10 vs GPL 4:3. Do **not** stretch — pillarbox.

## 2. Quick-Start Profiles (GPL-specific)

Apply to GPL as a **non-Steam game** shortcut or via Proton. Set per-game:
Quick Access Menu (QAM, `···` button) → Performance → enable **Use per-game profile**.

| Profile | Intended use | TDP | FPS cap | Refresh | FSR | Brightness | Battery* |
|---------|-------------|-----|---------|---------|-----|------------|----------|
| **Battery** | Solo, paddock, long flights | **6–7 W** | **30** | 60 Hz (LCD) / 60 Hz (OLED) | Off | 40–50% | LCD 5–6 h / OLED 6–8 h |
| **Balanced** *(recommended)* | League racing, casual | **7–8 W** | **40** (OLED) / **30** (LCD) | 40 Hz (OLED) / 60 Hz (LCD) | Off or Quality | 50% | LCD 3.5–5 h / OLED 4.5–6 h |
| **Crisp** | Competitive / FFB wheel docked | 8–10 W | 60 | 60 Hz | Off | 50–60% | LCD 2.5–3.5 h / OLED 3–4 h |
| **Docked 1080p** | External TV/monitor | 10–12 W | 30 | 60 Hz | **Quality** (render ~1024×640 → upscale) | — | plugged in |

\* Estimates for GPL alone (Light-3D). The Deck's 40/50 Wh battery lasts 2–8 h
generally; GPL draws far less than AAA so it sits at the long end.
Values from Switchblade/Tier1/TwoAverageGamers Steam Deck 2026 guides.

**How to dial in**:

1. Start at 15 W, 30 FPS, per-game profile ON, overlay = Medium/Advanced.
2. Drop TDP by 2 W, drive 2–3 laps at a heavy scene (Monza grid, Spa). Watch GPU%
   in the overlay.
3. When GPU hits 100% and FPS dips below cap, add 1–2 W back — that's your floor.
4. OLED only: try 40/40. If GPU stays <95% at floor TDP, keep it. LCD: stay at 30 or 60.
5. Brightness is the next biggest saver after TDP: 100% → 50% saves ~1.5–2.5 W
   continuously (~25–40% of total draw at 6 W TDP).

> **Do not** copy AAA 12–15 W settings for GPL. GPL at 15 W wastes heat/battery
> for zero gain. See table above: 6–8 W is the floor for this engine generation.

## 3. Resolution

- **Handheld native**: Keep Deck panel at **1280×800**. Let GPL pillarbox to 4:3.
  Options:
  - In GEM+ → Graphics: pick **1024×768** or **800×600** (period correct, sharp with no scaling).
  - Or force via `app.ini` / GEM+ `core.ini` equivalents; verify `lastRasterizerDLL` matches the resolution.
- **Do not** force GPL to 1280×800 stretched — cars/tracks distort and FFB feel shifts.
- If GPU-bound (rare for GPL), render at 960×600 + **FSR Quality** (77% scale) saves 1–2 W. On a 7" panel, softness is invisible; text remains legible. Avoid Balanced/Performance FSR for GPL (soft UI). See `docs/linux.md` for V2 rasterizer notes.
- **Docked 1080p**: The TV requires more pixels. Lock to **30 FPS**, drop in-game shadows/effects before raising render resolution. Test the busiest corner before calling it stable.

## 4. Framerate

- With **60fps patch** enabled (via GEM+ → Options → `60FPSv2.xml`), GPL can hit
  **36 / 60 fps**. Deck caps:
  - **30 fps** = 33.3 ms/frame — lowest power, fine for battery runs.
  - **40 fps at 40 Hz** (OLED feature) = 25 ms/frame — the sweet spot. Smoother than 30, far cheaper than 60.
  - **60 fps** = 16.7 ms/frame — only if physics/FFB feels better for your wheel; costs ~3–5 W more.
- **Match cap to refresh**: 40 fps **must** be at 40 Hz (OLED `40/40`), 30/60 at 60 Hz. Mismatched → judder.
- Disable **in-game V-Sync**; use Deck's QAM limiter instead (more power-efficient).
- If GPL's FFB feels odd at 40 fps, test 60 fps with TDP 9–10 W before filing a bug — some wheels prefer 60 Hz sampling.

## 5. Battery Saving — Priority Order

Biggest impact first. Stop when the target battery is reached.

| Priority | Setting | Saving | How (QAM → Performance) |
|----------|---------|--------|-------------------------|
| **1** | **TDP limit** | 5–15 W range | Set per-game TDP (6–8 W for GPL). Biggest lever. |
| **2** | **FPS cap** | 3–5 W | 30 or 40 (OLED). Never leave uncapped. |
| **3** | **FSR** (if render < native) | 1–2 W (Quality) | Scaling Filter → FSR → Quality (only if you downscaled render) |
| **4** | **Refresh match** | 1–3 W | Match Hz to FPS (40/40 OLED, 30/60 or 60/60 LCD) |
| **5** | **Brightness 50%** | 1.5–2.5 W | QAM slider or Settings → Display. Auto/adaptive OFF. |
| **6** | **Wi-Fi / BT off** | 0.3–1 W | QAM → Wi-Fi/BT toggles. Airplane Mode for offline single-player. |
| **7** | **Haptics / gyro off** | 0.2–0.5 W | Controller settings — disable trackpad haptics if not used. |

Further tips (from 2026 Deck guides):

- **Per-game profiles** — set once per mod/season, remembered per shortcut.
- **80% charge limit** — Settings → System → Battery — preserves Li-ion health if mostly docked.
- **Sleep vs hibernate** (SteamOS 3.8+): hibernate = 0 W (writes RAM to storage). Prefer for overnight.
- **Undervolt** (advanced, Settings unlocked via Vol-Up + Power): start at `-20 mV` CPU/GPU/SoC; test 30 min in heavy scene; push GPU −10 mV more if stable. Lower temps → less fan power. Do not attempt without experience.
- **MicroSD**: Install GPL to internal storage or a fast SD — GPL streams DATs; slow cards cause stutter that looks like performance. Internal NVMe is best.

## 6. Graphics Quality (what to lower first)

On Deck's 7" screen, drop in this order (biggest FPS/power win first):

1. **Shadows** High/Ultra → **Medium** (biggest gain)
2. **Anti-aliasing** → Low/Medium (less important handheld)
3. **Draw distance** (open tracks: Spa, Nurburgring)
4. **Dynamic Lighting** → **Off** (also helps Wine stability — see `docs/linux.md`)
5. **Texture detail** last — keep Medium/High if TDP headroom remains.

GEM+ Options often expose these via XML (e.g., `60FPSv2.xml`). Keep a per-mod
preset (e.g., 67 season vs 65 season can share the same GEM+ base).

## 7. Controls

- **Internal controls**: The Deck's thumbsticks map as XInput. Calibrate in
  GEM+ → Controls and in GPL → Player options. GPL expects single axis per input;
  map throttle/brake to triggers properly (may need Steam Input → Gamepad with
  joystick trackpads off).
- **Wheels** (docked USB): The Wine 7+ FFB bug (see `docs/linux.md:9`) applies
  under Proton too. For FFB wheels on Deck dock, prefer **Proton 6.3 / GE-Proton**
  pinned and the `event` device; or play without FFB on Proton 8+. Tools
  `oversteer` / `hid-tmff2` are not on SteamOS by default; install via
  `pacman`/`flatpak` in Desktop Mode (read-only FS caveat).
- **Gyro/trackpads**: Useful for menu navigation; disable haptics for battery if unused.

## 8. Launch on Deck (two modes)

### Gaming Mode — non-Steam shortcut

1. Desktop Mode → add GPL: Steam → Games → Add a Non-Steam Game →
   browse to `~/.wine/drive_c/Sierra/GPL/gpl.exe` (or `gplc67.exe` / `GEMP2.exe`).
2. Properties → Compatibility → **Force the use of specific Steam Play compatibility tool**
   → pin (e.g., `Proton 8.0-5` or `GE-Proton9-27`). Do not leave on "Experimental" for league use.
3. Launch Options (optional):
   ```
   taskset -c 0 gamemoderun %command%
   ```
   (`taskset` pins to one core as on desktop Linux; `gamemoderun` raises scheduling priority.)
4. Enable per-game QAM profile the first time you launch.

### Desktop Mode — direct Wine

Same as `docs/linux.md:11`:

```bash
WINEPREFIX=~/.wine taskset -c 0 wine 'c:\Sierra\GPL\gpl.exe'
# or via gplnx prefix
~/.local/share/GPL/pfx  # if using gplnx-style layout
```

Useful for mod installs and GEM+ patching; then return to Gaming Mode to play.

## 9. Verification Checklist (before a league race)

- [ ] Wine/Proton version pinned (don't use Experimental)
- [ ] GPL 1.2.0.2 / All-In-One + 67 Patch v1.3 applied in order
- [ ] GEM+ sees `C:\Sierra\GPL`, GEM.ini deleted, iGOR IP = `igor.gaiztor.com`
- [ ] `lastRasterizerDLL` = tested choice (`rastogl.dll` default; V2 if needed)
- [ ] Sounds = 3–4, Dynamic Lighting = Off
- [ ] Per-game QAM profile saved (TDP 7–8 W, FPS 30 or 40/40 OLED, brightness 50%)
- [ ] Offline/Airplane Mode if no iGOR; BT off if no wireless headphones
- [ ] Resolution verified pillarboxed (no stretch)
- [ ] 2–3 lap test at Monza/Spa grid — GPU% <95% at cap, no frame drops
- [ ] FFB expectation set (none on Proton 8+; full on pinned Proton 6.3/event device)

## 10. Known Issues on Deck

| Issue | Workaround |
|-------|------------|
| Desktop stuck 640×480 after GPL | Wrong Wine/Proton — pin 6.3/GE-Proton; logout/login restores res |
| No FFB on wheel (dock) | Proton 7+/8+ HID regression — pin Proton 6.3 or play without FFB |
| Tiny text at 1280×800 | Expected at 4:3 pillarbox; use 1024×768 GPL res, not stretched 1280×800 |
| iGOR list empty | `igor.ini` stale — set to `igor.gaiztor.com` (see `docs/linux.md:8`) |
| Stutter from SD | Move GPL to internal storage |
| CPU divide-by-zero crash | Ensure CPU fix patch + governor performance + `taskset -c 0` |

## 11. Sources

- Kleinfeld — *GPL on Linux Rev01* (2025-09-11): Wine version matrix, distro advice
- James — *How to run GPL in Wine* — CPU pinning, rasterizer prefs
- SRMZ — *GPL on Linux Mint how-to* — GEM+ fixups, NVIDIA driver 530
- gplnx — custom prefix layout `~/.local/share/GPL/pfx`
- Steam Deck 2026 guides:
  - Switchblade Gaming — TDP/FPS/render scale framework
  - Tier1Settings — 40/40 sweet spot, per-game TDP tuning
  - TwoAverageGamers — three profiles, FSR guidance
  - GamerHardware — ranked power savings (TDP > FPS cap > FSR > refresh > brightness)
  - JEU.VIDEO — 1280×800 native, per-game profiles
- WineHQ GPL 1.2.0.1 — Gold rating, GEM+ notes
- Docs: `docs/linux.md`, `docs/gpl-structure.md`, `docs/patches.md`

