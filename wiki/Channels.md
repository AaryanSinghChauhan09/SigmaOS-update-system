# Channels

## Channel → Pocket Mapping

| Channel | Pocket | Description |
|---------|--------|-------------|
| `stable` | `stable` | Production-ready releases; full support |
| `beta` | `testing` | Pre-release candidates; security fixes only after full-support window |
| `nightly` | `unstable` | Latest builds; no support window guarantee |
| `security` | `security` | Security-only fixes; available on all channels |
| custom | _(same as channel)_ | Falls through to raw channel name |

## Check Interval

The default check interval is 86400 seconds (24 hours). Configure it:

```sh
sigmaos-update config --interval 3600   # check hourly
sigmaos-update config --interval 86400  # check daily (default)
```

## Auto-Update Configuration

Auto-update is disabled by default. Enable it:

```sh
sigmaos-update config --auto-update true
```

When enabled, `sigmaos-update` applies available updates automatically
after each successful check. The systemd timer (see
[Systemd Integration](Systemd-Integration.md)) triggers this check daily.

## Configuration File

Stored at `$XDG_CONFIG_HOME/sigmaos/update.toml`:

```toml
channel = "stable"
auto_update = false
check_interval = 86400
notify_updates = true
```
