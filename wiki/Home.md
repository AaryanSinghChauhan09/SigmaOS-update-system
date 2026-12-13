# SigmaOS Update System

`SigmaOS-update-system` manages rolling-release package updates for SigmaOS:
checking for new packages, downloading and verifying them, applying via
`sigmaos-pacman`, and rolling back when needed.

## Quick Start

```sh
# Check for available updates on the stable channel
sigmaos-update check

# Check with JSON output (for scripting)
sigmaos-update check --json

# Apply all pending updates
sigmaos-update update

# Show current status
sigmaos-update status

# Roll back to the previous version
sigmaos-update rollback
```

## Navigation

- [Architecture](Architecture.md) — module map, data flow, design decisions
- [Development](Development.md) — build/test, contribution workflow, AI-agent rules
- [Channels](Channels.md) — channel → pocket mapping, check interval, auto-update
- [Rollback](Rollback.md) — rollback procedure, state file schema, version history
- [Systemd Integration](Systemd-Integration.md) — timer/service units, install steps
- [Changelog](Changelog.md) — version history

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
- [SigmaOS-mirror](https://github.com/AaryanSinghChauhan09/SigmaOS-mirror) — mirror probe, consulted before downloads
- [SigmaOS-first-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-first-boot) — calls update check on first run
- [SigmaOS-build-system](https://github.com/AaryanSinghChauhan09/SigmaOS-build-system) — produces packages consumed here
