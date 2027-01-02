# SigmaOS-update-system

SigmaOS rolling release update system — channel/pocket-based update manager

**Status:** Implemented · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `update_manager`, `release_channel`, `json_status`, `atomic_state`
- **Depends on:** `SigmaOS-config-system`, `SigmaOS-build-system`
- **Test evidence:** `42 tests: 31 unit (atomic, mirror, updater, channels), 7 integration (mock server, atomic state, corrupt recovery, JSON helpers, CLI check/status --json), 4 property-based (sort order, JSON round-trip, TOML round-trip, pocket stability)`
- **Next milestone:** GPG package verification, delta updates

## Modules

- `atomic`
- `channel`
- `error`
- `mirror`
- `notifier`
- `support`
- `updater`

## Overview

Channel/pocket-based rolling-release update manager for SigmaOS.

> **Status:** experimental prototype. The update server (`updates.sigmaos.org`)
> does not exist yet, so `check` returns an empty list on a live system.
> See [Known Gaps](wiki/Development.md) for the full list.

## Subcommands

### `sigmaos-update check`

Check for available updates.

```sh
sigmaos-update check                    # stable channel
sigmaos-update check --channel nightly  # nightly channel
sigmaos-update check --force            # skip interval check
sigmaos-update check --json             # JSON output
```

### `sigmaos-update update`

Fetch and install available updates.

```sh
sigmaos-update update
sigmaos-update update --channel beta
sigmaos-update update --dry-run         # show what would be installed
sigmaos-update update --force
```

### `sigmaos-update rollback`

Roll back to a previous version.

```sh
sigmaos-update rollback                  # roll back to previous
sigmaos-update rollback --version 0.1.0  # roll back to specific version
sigmaos-update rollback --list           # list available versions
```

### `sigmaos-update status`

Show the current update status.

```sh
sigmaos-update status
sigmaos-update status --detailed
sigmaos-update status --json
```

### `sigmaos-update config`

Configure update settings.

```sh
sigmaos-update config --channel stable
sigmaos-update config --auto-update true
sigmaos-update config --interval 43200   # 12 hours in seconds
```

## Environment Variables

| Variable | Default | Purpose |
|---|---|---|
| `SIGMAOS_LOG` | _(unset)_ | Log filter (e.g. `info`, `debug`, `sigmaos_update=trace`) |
| `SIGMAOS_MIRROR_BIN` | `sigmaos-mirror` | Path to mirror probe binary |
| `SIGMAOS_UPDATE_SERVER` | `https://updates.sigmaos.org` | Update server base URL |
| `SIGMA_PKG_BIN` | `sigmaos-pacman` | Package manager binary for installs |

## Build & Test

```sh
cargo build
cargo build --release           # produces target/release/sigmaos-update
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Run integration tests with the mock mirror:

```sh
SIGMAOS_MIRROR_BIN=tests/mock_mirror.sh cargo test
```

## Contributing

See [CONTRIBUTING.md](../CONTRIBUTING.md). Single `main` branch; feature branches
only for work needing tests, merged after CI is green.

## License

GPL-3.0-or-later

## What's next

- Declared next milestone: GPG package verification, delta updates
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-mirror](https://github.com/AaryanSinghChauhan09/SigmaOS-mirror) — mirror selection and health probing
- [SigmaOS-system-optimizer](https://github.com/AaryanSinghChauhan09/SigmaOS-system-optimizer) — system optimisation layer
- [SigmaOS-first-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-first-boot) — first-boot setup (consumes this component) — Post-install first-boot wizard for SigmaOS
- [SigmaOS-build-system](https://github.com/AaryanSinghChauhan09/SigmaOS-build-system) — build system (consumes this component) — SigmaOS package build system — build orchestration and packaging pipeline

## Depends on

- [SigmaOS-config-system](https://github.com/AaryanSinghChauhan09/SigmaOS-config-system) — SigmaOS declarative configuration system

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
