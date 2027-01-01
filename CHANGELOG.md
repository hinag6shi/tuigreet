# tuigreet Changelog

## 0.20.0-alpha.1

**Neon glyphs for Wayland** — try a soft, color-matched halo around the eyes, dragon, fireworks and login controls.

- Adjust the form and ASCII animation independently with `[theme.glow]`. Both intensities default to zero. The radius scales with the font.
- Glyph masks are cached. Background light stops at the login panel.
- The [New Year example](https://github.com/hinag6shi/tuigreet/blob/v0.20.0-alpha.1/contrib/new-year.toml) now includes glow. TTY output is unchanged.

### Preview before enabling it at login

Save [neon.toml](https://raw.githubusercontent.com/hinag6shi/tuigreet/v0.20.0-alpha.1/contrib/themes/neon.toml) and run the alpha binary in a Wayland session.

```sh
tuigreet --graphics --mock --config ./neon.toml
```

This is a pre-release. Dense animations with large halos can increase CPU usage. [Glow settings](https://github.com/hinag6shi/tuigreet/blob/v0.20.0-alpha.1/DOCUMENTATION.md#neon-glow)

## 0.19.0

**Happy New Year 2027!** Press **F4 → New Year 2027** to switch on the seasonal ASCII background.

- Golden digits shimmer over drifting snow and pine trees with twinkling lights.
- Fireworks launch automatically. Click the sky in Wayland to set off additional bursts.
- A compact year label fits small screens. The animation keeps the login form and controls clear.
- The optional [quiet Cage launcher](https://github.com/hinag6shi/tuigreet/blob/v0.19.0/DOCUMENTATION.md#quiet-cage-handoff) routes compositor messages to the system journal during login.

### Try it

```sh
tuigreet --graphics --mock --no-config --background new-year
```

For terminal mode, omit `--graphics`. Set `kind = "new-year"` under `[background]` to keep the animation at login. The alias `2027` also works. Existing backgrounds remain unchanged on upgrade.

### Arch Linux x86_64

Download the package and checksum file from this release into a new directory.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt &&
  sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.19.0-1-x86_64.pkg.tar.zst
```

Standalone GNU/Linux binaries are also available for x86_64, i686, aarch64 and armv7 hard float.

[Seasonal configuration](https://github.com/hinag6shi/tuigreet/blob/v0.19.0/contrib/new-year.toml) · [Documentation](https://github.com/hinag6shi/tuigreet/blob/v0.19.0/DOCUMENTATION.md) · [All changes](https://github.com/hinag6shi/tuigreet/compare/v0.18.0...v0.19.0)

## 0.18.0

**Wayland login with greetd and Cage is now available without `--mock`.**
The default remains TTY. The same Arch package and executable support both
interfaces. Upgrading does not switch your login screen automatically.

### Changes since the alpha

- Connect the native window to greetd for username, password, additional
  PAM challenges, retries and the selected desktop session.
- Wait for the session acknowledgement before exiting. Abort on IPC failure
  and cancel unfinished authentication on window close. Ctrl+Q exits previews only.
- Forward graphical power actions to the existing power handler. Avoid
  duplicate session requests for a remembered account and a single-user menu.
- Keep prompt content out of response logs. Add an isolated Cage login test.

### Also included since 0.17.0

The graphical backend provides a compositor-managed pointer, clickable menus,
interactive Eyes and Dragon, five UI palettes, per-button colors, free-form
Bézier panels, ASCII GIFs and silent full-color video via FFmpeg.
Choose from 11 interface languages with `general.locale`. The standard
password prompt follows the selected language. Existing TTY controls remain.

### Arch Linux x86_64

Download the package and checksum file from this release into a new directory.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt &&
  sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.18.0-1-x86_64.pkg.tar.zst
sudo pacman -S --needed cage wayland libxkbcommon ttf-dejavu
cage -- tuigreet --graphics --mock --no-config --background dragon
```

### Enable graphical login

Save your current greetd configuration and keep a recovery TTY available.
In `/etc/greetd/config.toml`, edit the existing `[default_session]` command.
Preserve your greeter user and any required desktop flags such as `--cmd niri`.

```toml
command = "/usr/bin/cage -s -- /usr/bin/tuigreet --graphics --background dragon"
```

Restore your previous command to switch back to TTY. The graphical flow was
tested in headless Cage with a test greetd protocol server. Physical seat,
PAM and real desktop handoff still require verification on the target machine.

Standalone GNU/Linux binaries are included for x86_64, i686, aarch64 and armv7 hard float.

[Deployment and recovery](https://github.com/hinag6shi/tuigreet/blob/v0.18.0/DOCUMENTATION.md#wayland-login) ·
[Configuration](https://github.com/hinag6shi/tuigreet/blob/v0.18.0/contrib/example.config.toml) ·
[All changes](https://github.com/hinag6shi/tuigreet/compare/v0.17.0...v0.18.0)

## 0.18.0-alpha.1

**First native Wayland preview.** Run it inside your existing Wayland
session or under Cage. Graphics requires `--mock` and cannot authenticate
users or launch a session. Use dummy input and keep your greetd command
unchanged. [0.17.0](https://github.com/hinag6shi/tuigreet/releases/tag/v0.17.0)
remains the stable TTY release.

![Dragon and a custom panel in Cage](https://raw.githubusercontent.com/hinag6shi/tuigreet/v0.18.0-alpha.1/contrib/assets/wayland-preview.png)

### Try it without installing

Download the binary for your architecture and `SHA256SUMS.txt` to a new
directory. For x86_64, run the following in a Wayland session.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt &&
  chmod +x ./tuigreet-0.18.0-alpha.1-x86_64 &&
  ./tuigreet-0.18.0-alpha.1-x86_64 --graphics --mock --no-config --background dragon
```

GNU/Linux binaries are also available for aarch64, i686 and armv7 hard
float. Install the Wayland client libraries, libxkbcommon and DejaVu Sans
Mono or set `TUIGREET_FONT` to a readable monospace TTF.

### What changed since 0.17.0

- A custom Rust renderer draws the interface in a Wayland window. It caches
  glyphs and panel outlines. The compositor draws the pointer independently
  of the character grid. No terminal emulator or GPM is required.
- Dragon follows the pointer. Eyes watch it and close when clicked. Open
  menus from the status bar, scroll to navigate and right-click to go back.
  **F4** switches backgrounds and **Ctrl+Q** exits the preview.
- Choose Sakura, Lagoon, Ember, Iris or Paper. Customize individual keys,
  captions, active buttons, menu selections, borders, titles and input colors.
  UI palettes leave background colors unchanged.
- Choose a glyph frame or draw a free-form Wayland outline with lines and
  quadratic or cubic Bézier curves in `[theme.shape]`. The form stays opaque
  for readability. Fixed the extra blank row below the login panel.
- Loop silent full-color video with `background.video.render = "native"`.
  MP4, WebM, MKV and GIF playback uses FFmpeg, two reusable buffers, speed
  control and fit, fill or stretch scaling. ASCII GIFs remain the default.
- Set `general.locale` to one of 11 translations or follow the system.
  Standard password prompts now match the interface language. Custom PAM
  challenges retain their wording. Russian menu translations are complete.
- Added limits on configuration size, outline complexity, surfaces and
  video dimensions. The decoder receives an open local file descriptor
  and a cleared environment. Use trusted media and an FFmpeg build at
  `/usr/bin/ffmpeg` with the `fd` input protocol.

### Arch Linux x86_64

**One package, one executable.** Installing the alpha replaces the installed
`greetd-tuigreet-hinag6shi-bin`. The default command still starts in TTY
mode. Download the package and checksum file from this release, then run

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt &&
  sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.18.0alpha1-1-x86_64.pkg.tar.zst
tuigreet --graphics --mock --no-config --background eyes
```

For Cage, run `cage -- tuigreet --graphics --mock --no-config --background dragon`.
To roll back, reinstall the verified 0.17.0 package with `pacman -U`.

### Known limits and documentation

The preview uses software rendering. Restart it after editing the config.
Resizing restarts video playback. The surface limit is 16,777,216 pixels.
Real graphical login and session handoff are still pending.

[User guide](https://github.com/hinag6shi/tuigreet/blob/v0.18.0-alpha.1/DOCUMENTATION.md) ·
[Screenshot config](https://github.com/hinag6shi/tuigreet/blob/v0.18.0-alpha.1/contrib/preview.toml) ·
[Themes](https://github.com/hinag6shi/tuigreet/tree/v0.18.0-alpha.1/contrib/themes) ·
[Video config](https://github.com/hinag6shi/tuigreet/blob/v0.18.0-alpha.1/contrib/video.toml) ·
[Full diff](https://github.com/hinag6shi/tuigreet/compare/v0.17.0...v0.18.0-alpha.1)

## 0.17.0

**This is the final TTY release of tuigreet.** Future development will
focus on Cage and a custom graphical backend. Stay on this tag for a
keyboard-only terminal greeter.

- Eyes look around independently. Dragon flies between random destinations
  and re-enters from different edges.
- Mouse controls, custom pointers, the GPM relay and its systemd units
  are removed. Press F4 to switch backgrounds.
- When upgrading from 0.16.0, disable `tuigreet-gpm.socket` if enabled.
  Remove obsolete `mouse_*` entries from `[terminal]`. The greeter no
  longer needs GPM. Other console applications may still use it.

### Arch Linux x86_64

Download the package and `SHA256SUMS.txt` into the same directory, then run

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.17.0-1-x86_64.pkg.tar.zst
```

Standalone Linux binaries are available for x86_64, aarch64, i686 and armv7 hard float.

## 0.16.0

- Choose a diamond or draw your own cursor with `mouse_art` in `[terminal]`.
- Tune console pointer speed with `mouse_speed`. Fine vertical movement
  stays precise and bottom buttons are easier to reach.
- Click an eye to close it. Eyes also react more strongly to nearby movement.
- Use the optional GPM relay when the greeter does not own its VT.
  The relay supports accelerated swipes on internal touchpads when using
  a scaled pointer, for example `mouse_speed = 160`.

### Arch Linux x86_64

Download the package and `SHA256SUMS.txt` into the same directory, then run

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.16.0-1-x86_64.pkg.tar.zst
```

Standalone Linux binaries are available for x86_64, aarch64, i686 and armv7 hard float.

The Arch package includes the relay but leaves it disabled. See the
[GPM setup instructions](https://github.com/hinag6shi/tuigreet/blob/v0.16.0/contrib/gpm/README.md)
for activation and manual installation on other distributions.

## 0.15.0

Click status actions and menu rows, scroll through choices, and right-click
to go back. Power actions still require Enter. Eyes now stay open for
8–16 seconds.

Linux virtual consoles can use the optional GPM daemon. The default ring
cursor hides when you type or after 2.5 seconds of inactivity. Configure
`mouse_cursor` and `mouse_hide_ms` in `[terminal]`. Keyboard input works
without GPM. The GPM integration was tested with simulated socket events.

### Arch Linux x86_64

Download the package and `SHA256SUMS.txt` into the same directory, then run

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.15.0-1-x86_64.pkg.tar.zst
```

Standalone Linux binaries are available for x86_64, aarch64, i686 and armv7 hard float.

## 0.14.0

Dragon is a new red-and-gold ASCII background. It follows the pointer in
terminals that report mouse movement and swims on its own on a Linux
virtual console. Its 80 body segments follow the path of the head, and
the whiskers trail behind as it turns.

Preview it with `tuigreet --mock --background dragon`. To enable it at
login, set `kind = "dragon"` in the `[background]` section of your config.

### Arch Linux x86_64

Download the package and `SHA256SUMS.txt` into the same directory, then run

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.14.0-1-x86_64.pkg.tar.zst
```

Standalone Linux binaries are available for x86_64, aarch64, i686 and armv7 hard float.

## 0.13.0

Try the new Eyes background with `tuigreet --mock --background eyes`.
The eyes follow the pointer in terminals that report mouse movement and
look around on their own on a Linux virtual console. To enable them at
login, set `kind = "eyes"` in `[background]`.

- Set `cell_width_px` and `cell_height_px` under `[terminal]` to match
  your font. These settings correct the proportions of Eyes, Japan Fish
  and GIFs and allow grid sizing from a configured DRM output.
- Animation playback skips missed frames to avoid bursts of redraws.

### Arch Linux x86_64

Download the package and `SHA256SUMS.txt` into the same directory, then run

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.13.0-1-x86_64.pkg.tar.zst
```

Standalone Linux binaries are available for x86_64, aarch64, i686 and armv7 hard float.

## 0.12.0

First release of the hinag6shi fork. On Arch Linux x86_64, download the
`.pkg.tar.zst` file and `SHA256SUMS.txt`, then run:

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.12.0-1-x86_64.pkg.tar.zst
tuigreet --mock --background japan-fish
```

Standalone Linux executables are available for x86_64, aarch64, i686 and
armv7 hard float. Use `chmod +x` on the downloaded executable before running it.

### Added

- Switch between DOOM Fire, Matrix, Japan Fish and custom GIF backgrounds
  with F4. Configure playback with `--background` or TOML.
- GIF backgrounds support custom glyphs, colors, scaling, brightness, contrast,
  inversion and playback speed. Loading and caching run off the UI thread.
- Preview the greeter without a running greetd instance using `--mock`.
- Suspend and hibernate actions are now available from the power menu. They use
  `loginctl suspend` and `loginctl hibernate` by default.
- `[power] suspend` and `[power] hibernate` configuration keys, plus the
  `--power-suspend` and `--power-hibernate` command-line options, allow
  overriding those actions.
- When user-menu filtering leaves exactly one eligible user, tuigreet now
  selects that user and begins session creation automatically.

### Changed

- `display.asterisks` is deprecated. Use `[secret] mode = "characters"` or
  `mode = "hidden"` instead. Existing configurations remain supported and emit a
  validation warning; `secret.mode` takes precedence when both are configured.
  The deprecated option **will be removed in a future release**.
- Configuration reload now uses the same configuration sources and command line
  overrides as initial startup.
- Higher-priority configuration files can now explicitly restore a setting to
  its default value, such as `show_time = false` or `width = 80`.

### Fixed

- Reloading configuration now replaces removed session commands, session
  directories, wrappers, and user-menu state instead of retaining stale values.
- Reloading session directories now refreshes the session-selection menu while
  retaining the selected session when it is still available.
- Explicit `secret.mode = "hidden"` and the legacy `display.asterisks = false`
  setting now correctly override lower-priority configuration layers.
- `[general] debug` and `log_file` now configure logging during startup.
- Constrained terminal sizes and narrow layouts no longer trigger unsigned
  arithmetic overflows while rendering.
- Corrected the documented names of several configuration environment variables.
- The top infobar now respects `layout.window_padding`.
- Background animations no longer bleed into the login form.
