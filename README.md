# tuigreet

An animated login screen for [greetd](https://git.sr.ht/~kennylevinsen/greetd).
Choose a session, switch ASCII backgrounds with **F4**, or try the native
Wayland preview with an interactive dragon, custom panel outlines and video.

| Choose a version | What it does |
| --- | --- |
| [0.17.0 · stable TTY](https://github.com/hinag6shi/tuigreet/releases/tag/v0.17.0) | Keyboard-only login through greetd. The final TTY release. |
| [0.18.0-alpha.1 · Wayland preview](https://github.com/hinag6shi/tuigreet/releases/tag/v0.18.0-alpha.1) | Graphical mock session for trying the new renderer. Runs under Cage or an existing Wayland compositor. |

> [!IMPORTANT]
> Keep **0.17.0** for real logins. Graphics requires `--mock`. It cannot
> authenticate users or start a desktop session. Leave your greetd command
> unchanged and use dummy input in the preview.

![Wayland preview with the Iris palette, an outlined panel and Dragon](contrib/assets/wayland-preview.png)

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

Download the package for your chosen release and its `SHA256SUMS.txt`
into a fresh directory. Run the corresponding commands there.

**[Wayland preview](https://github.com/hinag6shi/tuigreet/releases/tag/v0.18.0-alpha.1)** uses the same package and `/usr/bin/tuigreet` as stable.
Installing it replaces the installed version. For a test without changing
your login setup, use the [standalone executable](DOCUMENTATION.md#standalone-wayland-alpha).

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt &&
  sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.18.0alpha1-1-x86_64.pkg.tar.zst
tuigreet --graphics --mock --no-config --background eyes
```

To run the preview in its own compositor, install `cage` and use

```sh
cage -- tuigreet --graphics --mock --no-config --background dragon
```

**[Stable TTY](https://github.com/hinag6shi/tuigreet/releases/tag/v0.17.0)** installs `/usr/bin/tuigreet` and conflicts with the distribution greeter package.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt &&
  sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.17.0-1-x86_64.pkg.tar.zst
tuigreet --mock --background japan-fish
```

The releases also include standalone GNU/Linux executables for x86_64,
i686, aarch64 and armv7 hard float. See the [installation guide](DOCUMENTATION.md#installing-tuigreet)
and [greetd setup](DOCUMENTATION.md#configuration).

## Customize the preview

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
