# tuigreet Changelog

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
