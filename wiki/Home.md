# SigmaOS Update System — Wiki

Channel/pocket-based rolling-release update manager for SigmaOS.

## Quick Start

```sh
# Check for updates on the stable channel
sigmaos-update check

# Install available updates
sigmaos-update update

# See current status as JSON
sigmaos-update status --json
```

## Navigation

- [Architecture](Architecture.md) — module design, Mermaid diagrams, env-var reference
- [Channels](Channels.md) — channel → pocket mapping, check interval, auto-update config
- [Rollback](Rollback.md) — rollback procedure, state file schema, version history
- [Systemd Integration](Systemd-Integration.md) — timer/service files, install steps
- [Development](Development.md) — build/test, contribution workflow, AI-agent rules
- [Changelog](Changelog.md) — version history
