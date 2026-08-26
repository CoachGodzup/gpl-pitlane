# player.ini

**Location**: `players/<PlayerName>/player.ini`
**Modified by**: GUI (player profile setup), launcher (future)

## Keys

| Key | Section | Type | Description |
|-----|---------|------|-------------|
| `name` | `[ Player ]` | string | Display name |
| `wheel` | `[ Controls ]` | int | Steering wheel device ID |
| `pedals` | `[ Controls ]` | int | Pedals device ID |
| `shifter` | `[ Controls ]` | int | Shifter device ID (0 = keyboard) |
| `calib_wheel` | `[ Controls ]` | int | Wheel calibration flag |
| `resolution` | `[ Graphics ]` | string | Screen resolution (e.g. `1920x1080`) |
| `detail_bias` | `[ Graphics ]` | float | Detail level (-1.0 to 1.0) |
| `weather` | `[ Options ]` | int | Weather preset |
| `auto_shift` | `[ Options ]` | int (0/1) | Automatic shifting |
| `brake_help` | `[ Options ]` | int (0/1) | Braking assistance |
| `throttle_help` | `[ Options ]` | int (0/1) | Throttle assistance |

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
