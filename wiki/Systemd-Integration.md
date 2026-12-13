# Systemd Integration

## Unit File Contents

### `dist/sigmaos-update.service`

```ini
# Generated for SigmaOS rolling-release update
[Unit]
Description=SigmaOS rolling-release update check

[Service]
Type=oneshot
ExecStart=/usr/bin/sigmaos-update check
```

### `dist/sigmaos-update.timer`

```ini
# Generated for SigmaOS rolling-release update
[Unit]
Description=SigmaOS rolling-release update check

[Timer]
OnCalendar=daily
Persistent=true

[Install]
WantedBy=timers.target
```

## Install Steps

```sh
# Copy unit files
sudo cp dist/sigmaos-update.service /etc/systemd/system/
sudo cp dist/sigmaos-update.timer  /etc/systemd/system/

# Enable and start the timer
sudo systemctl daemon-reload
sudo systemctl enable --now sigmaos-update.timer

# Verify the timer is active
systemctl status sigmaos-update.timer
```

## PKGBUILD Note

The `dist/` files should be shipped via the PKGBUILD in the SigmaOS
package repository. Add to the `package()` function:

```sh
install -Dm644 dist/sigmaos-update.service \
    "${pkgdir}/usr/lib/systemd/system/sigmaos-update.service"
install -Dm644 dist/sigmaos-update.timer \
    "${pkgdir}/usr/lib/systemd/system/sigmaos-update.timer"
```
