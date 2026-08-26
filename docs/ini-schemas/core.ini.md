# core.ini

**Location**: `core.ini` (GPL root)
**Modified by**: Patch engine (Bandwidth Patch, 67 Patch), config module

## Keys

| Key | Section | Type | Default | Description |
|-----|---------|------|---------|-------------|
| `show_meters` | `[ Debug ]` | int (0/1) | `0` | 0 = Off, 1 = On (Alt-m to toggle) |
| `disable_ipx` | `[ Tasks ]` | int (0/1) | `0` | Disable IPX network support |
| `disable_net` | `[ Tasks ]` | int (0/1) | `0` | Disable all network support |
| `bcast_send_freq` | `[ Tasks ]` | float | `4.0` | Broadcast frequency in seconds |
| `bcast_augment_status` | `[ Tasks ]` | int | `0` | Augment broadcast status |
| `bcast_listserv_req_freq` | `[ Tasks ]` | float | `10.0` | Request race list frequency |
| `bcast_ping_disable` | `[ Tasks ]` | int (0/1) | `0` | Disable response to pings |
| `net_server_port` | `[ Tasks ]` | int (0=auto) | `0` | Server port number |
| `net_client_send_every` | `[ Tasks ]` | int | `3` | Client packet frequency |
| `net_client_send_size` | `[ Tasks ]` | int | `84` | Client packet size |
| `net_server_send_every` | `[ Tasks ]` | int | `3` | Server packet frequency |
| `net_server_send_size` | `[ Tasks ]` | int | `384` | Server packet size |

## Notes

- The Bandwidth Patch modifies `bcast_*` and `net_*` values to increase visible cars online.
- The 67 Patch may add mod-specific sections.
- GPL Pitlane writes an optimized default `core.ini` during base installation.
- The `show_meters` key is toggled in-game with Alt-m, not typically set via config.
- Full key list is very long; above are the commonly modified entries.
