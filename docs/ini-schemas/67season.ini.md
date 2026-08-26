# 67season.ini (and other *season.ini files)

**Location**: `seasons/67season.ini`
**Modified by**: Mod manager (when installing tracks or mods)

## Structure

Season INI files define the race schedule. Each event maps to a track.

## Top-level Keys

| Key | Type | Description |
|-----|------|-------------|
| `numEvents` | int | Total number of events in the season |

## Event Sections

Each event is a `[EventN]` section where N starts at 1.

| Key | Type | Example | Description |
|-----|------|---------|-------------|
| `name` | string | `XXVII Grand Prix de Belgique` | Full event name |
| `shortname` | string | `Belgian GP` | Short display name |
| `trackdirectory` | string | `spa67` | Track folder name (must match `tracks/<name>/`) |
| `month` | int | `6` | Race month (1-12) |
| `day` | int | `18` | Race day |
| `numberOfLaps` | int | `28` | Number of laps |
| `startingGrid` | int | `5` | Starting grid layout index |

## Example

```ini
numEvents=4

[Event1]
name=XXIII Dutch Grand Prix
shortname=Dutch GP
trackdirectory=zandvort
month=7
day=7
numberOfLaps=35
startingGrid=3

[Event2]
name=XIII Belgian Grand Prix
shortname=Belgian GP
trackdirectory=spa67
month=6
day=18
numberOfLaps=28
startingGrid=5
```

## Other Season Files

- `LGseason.ini` — Single race selection list (same format, used for quick race)
- `c18.ini` — Championship sequence (same format, defines race order)
- `65season.ini`, `66season.ini`, etc. — Mod-specific season files

## Notes

- The `trackdirectory` value must exactly match a folder name under `tracks/`.
- GEM+ manages season files separately from the base `67season.ini`.
- Some mods ship their own season INI files that get extracted to `seasons/`.
- When adding a track, the installer increments `numEvents` and appends a new `[EventN]` section.
