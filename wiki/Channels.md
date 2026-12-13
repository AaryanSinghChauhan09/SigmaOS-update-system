# Channels

## Channel → Pocket Mapping

| Channel | Pocket | Description |
|---|---|---|
| `stable` | `stable` | Production-ready releases; widest testing |
| `beta` | `testing` | Pre-release candidates; moderate stability |
| `nightly` | `unstable` | Latest builds; may contain regressions |
| `security` | `security` | Security-only updates on any channel |
| _(custom)_ | _(same)_ | Any other string passes through unchanged |

The pocket name is used by the future `sigmaos-pockets` repository for
Debian-style repository routing.

## Check Interval

The default check interval is **86400 seconds** (24 hours). Configure it:

```sh
sigmaos-update config --interval 43200   # 12 hours
```

The timer (`dist/sigmaos-update.timer`) adds a randomised delay of up to
30 minutes to spread load across machines.

## Auto-Update

Auto-update is **off** by default. Enable it:

```sh
sigmaos-update config --auto-update true
```

When enabled, `sigmaos-update update` runs unattended via the systemd timer.
