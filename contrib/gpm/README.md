# GPM relay for greetd

Use this optional helper when GPM rejects the greeter because another account
owns the VT. It requires a build of tuigreet that supports
`/run/tuigreet-gpm.sock`. The original v0.15.0 binary uses only `/dev/gpmctl`.

The socket unit permits the `greeter` account to connect. Check that this
matches the account in greetd's default session. The helper runs as root
with an empty capability set. It checks the peer's active logind session
and class, takes the VT number from logind, and subscribes to GPM with
console selection and paste suppressed. It forwards events in one direction
and disconnects on session deactivation or client exit.

The Arch package from v0.16.0 includes the relay and units. With the default
`greeter` account, install `gpm` and run
`sudo systemctl enable --now gpm.service tuigreet-gpm.socket`.
The packaged helper lives at `/usr/lib/tuigreet/tuigreet-gpm`. A manual unit
in `/etc/systemd/system` takes precedence over the packaged unit.

## Manual installation

Install GPM, systemd development headers and a C compiler.
From the repository root, build and install the helper and units.

```sh
cc -O2 -Wall -Wextra -fstack-protector-strong -D_FORTIFY_SOURCE=3 \
  contrib/gpm/tuigreet-gpm.c -lsystemd -o ./tuigreet-gpm
sudo install -Dm755 ./tuigreet-gpm /usr/local/libexec/tuigreet-gpm
sudo install -m644 contrib/gpm/tuigreet-gpm.socket contrib/gpm/tuigreet-gpm@.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now gpm.service tuigreet-gpm.socket
```

At the next login screen, move the mouse and drag over a menu. The ring
should follow the pointer without selecting text. Select Eyes and approach
an eye to check gaze and pupil dilation. To investigate a connection error,
run `journalctl -b -u 'tuigreet-gpm@*' -u gpm.service`.

To restore direct GPM connections, disable the socket with
`sudo systemctl disable --now tuigreet-gpm.socket` before the next login.

## Internal touchpad

With a scaled GPM pointer (for example `mouse_speed = 160`), the relay
accelerates closely spaced movements when the internal touchpad's X or Y
position changes. An isolated step keeps its normal speed. The relay uses
udev to locate the built-in pad and queries its absolute axes only during
GPM motion. If unavailable, the usual GPM behavior remains. GPM merges
pointing devices, so simultaneous mouse and touchpad movement cannot be
separated reliably.

Check device detection with `sudo /usr/local/libexec/tuigreet-gpm --check-touchpad`.
To test the speed curve without a device, compile `contrib/gpm/test-touchpad.c`
with `-lsystemd` and run the resulting executable.
