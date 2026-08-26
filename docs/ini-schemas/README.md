# INI Schemas

GPL Pitlane edits several INI files during installation, patching, and mod management. Every INI file we touch is documented here with its schema, valid values, and which code paths modify it.

## Policy

**Every INI edit must be documented.** When adding or changing code that writes to an INI file:

1. Create or update the corresponding schema file in this directory
2. Document every key that the code reads or writes
3. Note which module/function modifies it
4. Include example values

This ensures future developers (human or AI) can understand and safely modify INI handling code.

## Files

| INI File | Location | Modified By | Schema |
|----------|----------|-------------|--------|
| `core.ini` | GPL root | Patch engine, config module | [core.ini.md](core.ini.md) |
| `67season.ini` | `seasons/` | Mod manager | [67season.ini.md](67season.ini.md) |
| `player.ini` | `players/<name>/` | GUI (player setup) | [player.ini.md](player.ini.md) |
| `track.ini` | `tracks/<name>/` | Read-only (never modified) | — |

## Adding a New INI

When GPL Pitlane starts editing a new INI file:

1. Create `docs/ini-schemas/<filename>.md`
2. Use the template below
3. Add a row to the table above

### Template

```markdown
# <filename>.ini

**Location**: `<path relative to GPL root>`
**Modified by**: `<module or function name>`

## Keys

| Key | Section | Type | Default | Description |
|-----|---------|------|---------|-------------|
| `key` | `[section]` | string/int/float | `value` | What it does |

## Example

```ini
[section]
key=value
```

## Notes

- Any caveats or gotchas
```
