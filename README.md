# tuigreet

An animated login screen for [greetd](https://git.sr.ht/~kennylevinsen/greetd).
Choose a session, switch ASCII backgrounds with **F4**, or try the native
Wayland interface with an interactive dragon, custom panel outlines and video.

[Download 0.19.0](https://github.com/hinag6shi/tuigreet/releases/tag/v0.19.0).
One executable supports terminal login by default and Wayland login with
`--graphics`. Use `--mock` only for local previews with dummy credentials.

![Wayland interface with the Iris palette, an outlined panel and Dragon](contrib/assets/wayland-preview.png)

[Full documentation](DOCUMENTATION.md) · [Example configuration](contrib/example.config.toml) · [Changelog](CHANGELOG.md)

## Try the Wayland preview

From the repository root in an existing Wayland session, run

```sh
cargo run --locked -p tuigreet --features graphics -- --graphics --mock --config contrib/preview.toml
```

This loads the [screenshot configuration](contrib/preview.toml). The default
font is DejaVu Sans Mono (`ttf-dejavu` on Arch). Set `TUIGREET_FONT` to a
monospace TTF path to use a different font.

Move the pointer to guide Dragon. Press **F4**, choose **Eyes** and click
an eye to close it. Click a status button to open its menu, scroll to
move the selection and right-click to go back. **Ctrl+Q** exits.

Plain `cargo run` starts the terminal greeter and expects `GREETD_SOCK`
from greetd. Use the command above to preview the interface locally.

## Arch Linux x86_64

Download the Arch package and `SHA256SUMS.txt` from
[0.19.0](https://github.com/hinag6shi/tuigreet/releases/tag/v0.19.0)
to a fresh directory. The package upgrades the same `/usr/bin/tuigreet`.
Installing it leaves the existing greetd command in place.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt &&
  sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.19.0-1-x86_64.pkg.tar.zst
sudo pacman -S --needed cage wayland libxkbcommon ttf-dejavu
cage -- tuigreet --graphics --mock --no-config --background dragon
```

## Enable Wayland login

Keep a working recovery TTY and a copy of your current greetd configuration.
After testing the preview, replace only the `command` in the existing
`[default_session]` of `/etc/greetd/config.toml`. Keep your greeter user.

```toml
command = "/usr/bin/cage -s -- /usr/bin/tuigreet --graphics --background dragon"
```

Keep any existing session flags such as `--cmd niri` after `--graphics`.
Only greetd supplies the login socket. The compositor exits after the greeter
receives the session acknowledgement. Restore the previous command to return
to TTY. Read the [deployment and recovery guide](DOCUMENTATION.md#wayland-login)
before switching. The release was exercised against a test greetd server.
Verify PAM and session startup on your own hardware.

The releases also include standalone GNU/Linux executables for x86_64,
i686, aarch64 and armv7 hard float. See the [installation guide](DOCUMENTATION.md#installing-tuigreet)
and [greetd setup](DOCUMENTATION.md#configuration).

To keep Cage startup messages off the login console during handoff, use
the [quiet Cage launcher](DOCUMENTATION.md#quiet-cage-handoff) on systemd.

## Customize the preview

Try [New Year 2027](contrib/new-year.toml) with falling snow and interactive fireworks.

```sh
cargo run --locked -p tuigreet --features graphics -- --graphics --mock --config contrib/new-year.toml
```

For [neon glow](DOCUMENTATION.md#neon-glow) on the eyes and login form,
use `--config contrib/themes/neon.toml` in the same command.

Start with a [theme file](contrib/themes) or edit a copy of
[preview.toml](contrib/preview.toml). Pass it with `--config` and omit
`--no-config`. Restart the preview to load your edits.

```toml
[general]
locale = "ru-RU"

[theme]
preset = "iris"
frame = "rounded"
border = "#b8a4ff"
container = "#161825"

[theme.keys]
power = "#ff9889"
background = "#92ead3"

[background]
kind = "eyes"
```

| Feature | Guide |
| --- | --- |
| Language | [11 locales, automatic selection and password prompts](DOCUMENTATION.md#interface-language) |
| Appearance | [Five palettes, custom colors, frames, keycaps and menu selections](DOCUMENTATION.md#theming) |
| Free-form outlines | [Draw a closed path with lines and Bézier curves](DOCUMENTATION.md#free-form-panel-outline-wayland-preview) |
| Animated backgrounds | [Dragon, Eyes, Japan Fish, Matrix, DOOM Fire and ASCII GIFs](DOCUMENTATION.md#background-animations) |
| Full-color playback | [Loop local MP4, WebM, MKV or GIF files using FFmpeg](DOCUMENTATION.md#full-color-video-wayland-preview) |
| Development | [Tests](DOCUMENTATION.md#running-the-tests) and [release automation](DOCUMENTATION.md#release-automation) |

## License

<!-- markdownlint-disable MD059 -->

Following the original source, this project is made available under GNU General
Public License version 3 (GPLv3). See [LICENSE](LICENSE) for more details on the
exact conditions. An online copy is provided
[here](https://www.gnu.org/licenses/gpl-3.0.en.html).

### Attributions

This project builds on [NotAShelf’s fork](https://github.com/NotAShelf/tuigreet)
of [tuigreet](https://github.com/tuigreet/tuigreet), originally written by
[Antoine Popineau](https://github.com/apognu). Thanks to the contributors
to both projects.

<!-- markdownlint-enable MD059 -->
