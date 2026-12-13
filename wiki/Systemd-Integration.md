# Systemd Integration

## Unit Files

Both files live in `dist/` in the repository.

### `dist/sigmaos-update.timer`

```ini
# Generated for SigmaOS rolling-release update
[Unit]
Description=SigmaOS Update Timer

[Timer]
OnBootSec=10min
OnUnitActiveSec=24h
Persistent=true
RandomizedDelaySec=30min
Unit=sigmaos-update.service

[Install]
WantedBy=timers.target
```

### `dist/sigmaos-update.service`

```ini
# Generated for SigmaOS rolling-release update
[Unit]
Description=SigmaOS Update Service
After=network-online.target
Wants=network-online.target

[Service]
Type=oneshot
ExecStart=/usr/bin/sigmaos-update check
Environment=SIGMAOS_LOG=info

[Install]
WantedBy=multi-user.target
```

## Install Steps

```sh
# Copy unit files
sudo install -Dm644 dist/sigmaos-update.service /etc/systemd/system/
sudo install -Dm644 dist/sigmaos-update.timer  /etc/systemd/system/

# Install the binary
sudo install -Dm755 target/release/sigmaos-update /usr/bin/sigmaos-update

# Enable and start the timer
sudo systemctl daemon-reload
sudo systemctl enable --now sigmaos-update.timer

# Check timer status
systemctl status sigmaos-update.timer
```

## PKGBUILD Note

A future PKGBUILD in the SigmaOS-build-system repository should install
the unit files and binary and run `systemctl daemon-reload` in `post_install`.
