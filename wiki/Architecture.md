# Architecture

## Module Map

```mermaid
graph TD
    CLI["sigmaos-update CLI\n(src/main.rs)"]
    LIB["sigmaos_update_system library\n(src/lib.rs)"]
    UPDATER["updater module\n(src/updater.rs)"]
    CHANNEL["channel module\n(src/channel.rs)"]
    NOTIFIER["notifier module\n(src/notifier.rs)"]
    SUPPORT["support module\n(src/support.rs)"]
    ERROR["error module\n(src/error.rs)"]
    ATOMIC["atomic module\n(src/atomic.rs)"]
    MIRROR["mirror module\n(src/mirror.rs)"]
    LOG["tracing subscriber\n(SIGMAOS_LOG env)"]
    STATE["$XDG_STATE_HOME/sigmaos/\nupdate-state.json (0600)"]
    CONFIG["$XDG_CONFIG_HOME/sigmaos/\nupdate.toml"]

    CLI --> LIB
    CLI --> LOG
    LIB --> UPDATER
    LIB --> CHANNEL
    LIB --> NOTIFIER
    LIB --> SUPPORT
    LIB --> ERROR
    LIB --> ATOMIC
    LIB --> MIRROR
    UPDATER -->|atomic write 0600| STATE
    UPDATER -->|atomic write| CONFIG
    UPDATER -->|shell-out optional| MIRRORBIN["sigmaos-mirror probe\n(SIGMAOS_MIRROR_BIN)"]
    UPDATER -->|HTTPS| SERVER["updates.sigmaos.org\n(SIGMAOS_UPDATE_SERVER override)"]
    UPDATER -->|sigmaos-pacman -U| PACMAN["sigmaos-pacman\n(SIGMA_PKG_BIN override)"]
    ATOMIC -->|.tmp + rename| STATE
    ATOMIC -->|.tmp + rename| CONFIG
```

## Cross-Component Relationships

```mermaid
graph LR
    UPDATE["SigmaOS-update-system"]
    MIRROR["SigmaOS-mirror"]
    FIRSTBOOT["SigmaOS-first-boot"]
    OPT["SigmaOS-arch-system-optimizer"]
    BUILD["SigmaOS-build-system"]

    MIRROR -->|probe before download| UPDATE
    FIRSTBOOT -->|calls update check on first run| UPDATE
    UPDATE -->|calls apply after update| OPT
    BUILD -->|produces packages| UPDATE
```

## Module Descriptions

| Module | Responsibility |
|--------|---------------|
| `src/main.rs` | CLI entry point (clap); initialises tracing; routes subcommands |
| `src/updater.rs` | Core logic: check, update, rollback, status, config; JSON serialisation |
| `src/atomic.rs` | `write_atomic()` helper: `.tmp` write + `rename` + mode set |
| `src/mirror.rs` | `probe_mirrors()`: shells out to `sigmaos-mirror probe` via `SIGMAOS_MIRROR_BIN` |
| `src/channel.rs` | `UpdateChannel` enum; channel → pocket mapping |
| `src/notifier.rs` | Best-effort desktop notification via `notify-send` |
| `src/support.rs` | Support lifecycle windows (Full/SecurityOnly/EndOfLife) |
| `src/error.rs` | `UpdateError` enum; all error variants |

## Design Decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Logging | `tracing` + `tracing-subscriber`, `SIGMAOS_LOG` env | Uniform across SigmaOS fleet |
| Atomic write | `.tmp` sibling + `std::fs::rename` | No corrupt state on crash |
| State file mode | `0600` | Version history not public |
| Mirror probe | Shell-out via `SIGMAOS_MIRROR_BIN` env override | Loose coupling; testable |
| JSON output | `serde_json` (already a dep) | Enables scripting and GUI integration |
| Systemd units | `dist/*.timer` / `dist/*.service` | Standard Arch/Debian convention |
| Property tests | `proptest` | Matches SigmaOS fleet standard |
| Binary name | `sigmaos-update` | Explicit `[[bin]]` in `Cargo.toml` |
| Rolling release | No git tags | HEAD of `main` is always current |

## Environment Variable Reference

| Variable | Default | Purpose |
|----------|---------|---------|
| `SIGMAOS_LOG` | `warn` | Log level (`trace`/`debug`/`info`/`warn`/`error`) |
| `SIGMAOS_UPDATE_SERVER` | `https://updates.sigmaos.org` | Override update server URL |
| `SIGMAOS_MIRROR_BIN` | `sigmaos-mirror` | Override mirror probe binary path |
| `SIGMA_PKG_BIN` | `sigmaos-pacman` | Override package manager binary |
