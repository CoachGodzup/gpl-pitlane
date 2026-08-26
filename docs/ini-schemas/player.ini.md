# player.ini

**Location**: `players/<PlayerName>/player.ini`
**Modified by**: GUI (player profile setup), launcher, `controller-compatibility` agent

> Settaggi ottimali per controller Bluetooth (Xbox Series X, PS5 DualSense) e volanti
> sono documentati in `docs/controller-settings.md`. Questo file è l'INI schema
> di riferimento; Pitlane scrive solo le chiavi sotto con backup in
> `repository/controllers/<epoch>/`.

## Keys — General

| Key | Section | Type | Description |
|-----|---------|------|-------------|
| `name` | `[ Player ]` | string | Display name |
| `resolution` | `[ Graphics ]` | string | Screen resolution (e.g. `1920x1080`) |
| `detail_bias` | `[ Graphics ]` | float | Detail level (-1.0 to 1.0) |
| `weather` | `[ Options ]` | int | Weather preset |
| `auto_shift` | `[ Options ]` | int (0/1) | Automatic shifting |
| `brake_help` | `[ Options ]` | int (0/1) | Braking assistance |
| `throttle_help` | `[ Options ]` | int (0/1) | Throttle assistance |

## Keys — Controls (gestite da `controller-compatibility`)

GPL legge i controller via **DirectInput** (`joy.cpl`), max 2 dispositivi (Controller A/B).
L'ordine Windows = ordine GPL. Vedi `docs/controller-settings.md` per decision tree e preset.

| Key | Section | Type | Default | Description |
|-----|---------|------|---------|-------------|
| `wheel` | `[ Controls ]` | int | `0` | Device ID volante / stick sterzo (joy.cpl order, 1-based in alcune build). 0 = tastiera |
| `pedals` | `[ Controls ]` | int | `0` | Device ID pedali / throttle+brake |
| `shifter` | `[ Controls ]` | int | `0` | Device ID shifter (0 = tastiera/auto, >0 = DirectInput device) |
| `calib_wheel` | `[ Controls ]` | int | `0` | Flag calibrazione volante (1 = calibrated) |
| `steeringLinearity` | `[ Controls ]` | float / int | `0` (linear) | `0` = lineare (volanti), `~0.7` = non-lineare 70% (gamepad — slider GPL) |
| `forceFeedbackStrength` | `[ Controls ]` / `[ ForceFeedback ]` | int 0–100 | `70` | Intensità FFB (solo volanti DirectInput FFB). Ignorato su pad senza FFB |

### Preset di riferimento (dettagli completi in `docs/controller-settings.md`)

| Controller | `wheel` | `pedals` | Linearity | FFB | Nota |
|---|---|---|---|---|---|
| Xbox Series X (BT/USB) — layout Stick-Y | 1 | 1* | 0.70 | 0 | *Throttle/Brake su Left Stick Y, evita trigger Z combinata |
| PS5 DualSense (BT/USB) | 1 | 1* | 0.70 | 0 | Stesso layout Xbox; no DS4Windows per GPL standalone |
| Logitech G29/G923 (360°) | 1 | 1–2 | 0.0 | 65–80 | `Operating Range 360°`, damper 0, combined OFF |
| Thrustmaster T300/TX (360–540°) | 1 | 1–2 | 0.0 | 60–75 | Combined OFF, auto-center = By game |
| Fanatec CSL/DD (SEN 360) | 1 | 2 | 0.0 | 55–65 | DRI -02, deadzone 0, merge vJoy se 3 USB |

> Pitlane non scrive mai queste chiavi senza: (1) backup `repository/controllers/<ts>/player.ini.bak`,
> (2) merge (preserva binding utente non toccati), (3) entry in `gpl-pitlane.toml [controllers]`.

## Example

```ini
[Player]
name=MyName

[Controls]
wheel=1
pedals=2
shifter=0

[Graphics]
resolution=1920x1080
detail_bias=0.8

[Options]
auto_shift=0
brake_help=0
throttle_help=0
```

## Notes

- Each mod should have its own player profile to avoid control/graphic conflicts.
- The `detail_bias` range is approximately -1.0 (min) to +1.0 (max).
- GPL creates this file on first launch when the user enters a name.
- GPL Pitlane can pre-create player profiles with sensible defaults.
