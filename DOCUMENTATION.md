# tuigreet documentation

[Quick start](README.md) · [Preview](#wayland-preview) · [Installation](#installing-tuigreet) · [Configuration](#configuration) · [Themes](#theming) · [Testing](#running-the-tests)

[0.19.0][release] supports keyboard-only TTY login and native Wayland login
through [greetd]. Both use the same executable. The examples below use
`--mock` for previewing the interface without authentication.

[release]: https://github.com/hinag6shi/tuigreet/releases/tag/v0.19.0
[greetd]: https://git.sr.ht/~kennylevinsen/greetd

## Wayland login

Use the release executable with the graphics feature. Debug builds
intentionally request `true` instead of starting the selected desktop.
To build the executable from source, run

```sh
cargo build --locked --release -p tuigreet --features graphics
```

1. Install Cage, Wayland client libraries, libxkbcommon and DejaVu Sans Mono.
   Ensure a desktop session is installed or supply your existing `--cmd`.
2. Run `cage -- tuigreet --graphics --mock --no-config --background eyes`
   to test rendering. Use dummy input. Check your keyboard layout in Cage.
3. Save a backup of `/etc/greetd/config.toml`. Keep a second working TTY
   available. Only use trusted, administrator-controlled configuration,
   fonts, commands and media readable by the greeter account.
4. In the existing `[default_session]`, keep the current user and change
   the command as shown below. Preserve your existing session flags.

```toml
command = "/usr/bin/cage -s -- /usr/bin/tuigreet --graphics --background eyes"
```

5. Test at the next login after saving your work. Do not restart greetd
   from an active desktop session. If the screen fails, switch to another
   TTY, restore the saved configuration and reboot when ready.
   Inspect `journalctl -b -u greetd` for startup errors.

The compositor hosts the login window. greetd owns authentication, PAM
and launching the selected desktop. The graphical client uses the same
IPC flow as TTY and exits after acknowledgement. Ctrl+Q exits only in
mock mode. A missing socket or an interrupted login fails closed.

See the [ArchWiki greetd guide](https://wiki.archlinux.org/title/Greetd)
for session and compositor setup.

### Quiet Cage handoff

On systemd, install the [launcher](contrib/tuigreet-cage) from a trusted
checkout. It clears the login VT, hides the text cursor and routes Cage
and its child’s standard output and errors to the journal. VT switching
remains available through Cage’s `-s` flag.

```sh
sudo install -Dm755 contrib/tuigreet-cage /usr/local/bin/tuigreet-cage
```

Replace the `/usr/bin/cage -s --` prefix in your existing greetd command
with `/usr/local/bin/tuigreet-cage`. Keep the greeter path and arguments.

```toml
command = "/usr/local/bin/tuigreet-cage /usr/bin/tuigreet --graphics --background eyes"
```

Without arguments the launcher runs `/usr/bin/tuigreet --graphics`.
Read logs with `journalctl -b -t tuigreet-cage`. To revert, restore the
original Cage command. The desktop compositor manages its own output
after login.

## Wayland preview

Build from this checkout and run inside a Wayland session. On Arch Linux,
the default font comes from `ttf-dejavu`. Set `TUIGREET_FONT` to the path
of another monospace TTF to override it.

```sh
cargo build --locked -p tuigreet --features graphics
./target/debug/tuigreet --graphics --mock --no-config --background eyes
```

With the `cage` package installed, try the same preview under Cage.

```sh
cage -- ./target/debug/tuigreet --graphics --mock --no-config --background dragon
```

The compositor draws the pointer independently of the text grid. Move it
to guide Dragon or attract the eyes, click an eye to close it, or press
**F4** to switch backgrounds. **Ctrl+Q** exits. No terminal emulator or GPM
is required. Remove `--mock` only when launching the greeter from greetd.

### Controls and troubleshooting

| Input or symptom | Action |
| --- | --- |
| F2, F3, F4, F12 | Edit command, select session, switch background, open power menu. These defaults are configurable. |
| Left click, wheel, right click | Activate a button or row, navigate a menu, go back. Power selections require keyboard confirmation. |
| Pointer motion | Dragon follows the pointer and Eyes track it. Click an eye to close it. The compositor controls pointer speed and appearance. |
| `GREETD_SOCK must be defined` | Use `--mock` for local tests. Real login needs a launch by greetd. |
| Unknown `--graphics` | Build with `--features graphics` or use the preview executable. |
| No window | Start in a Wayland session or run through Cage. Windows below 400 × 240 logical pixels show a blank surface. |
| Font load failure | Install DejaVu Sans Mono or set `TUIGREET_FONT` to a readable monospace TTF. |
| Configuration ignored | Remove `--no-config`, pass `--config path/to/file.toml` and restart the graphical preview. |
| Video stays blank | Check the terminal output, file permissions, codec support and `/usr/bin/ffmpeg -protocols` for the `fd` input protocol. |

The window uses a software renderer with a glyph cache. Text and click targets
follow the character grid while the system pointer moves independently.
The surface limit is 16,777,216 pixels. Enter only dummy credentials during
testing. The automated protocol test uses synthetic prompts and does not exercise PAM or a physical seat.

### Full-color video (Wayland preview)

Use a trusted local clip and an FFmpeg build at `/usr/bin/ffmpeg` with the
`fd` input protocol. The preview loops the first video
stream silently. The form and controls stay opaque over the moving image.

```sh
./target/debug/tuigreet --graphics --mock --config contrib/video.toml --video-path /path/to/clip.mp4
```

To combine a clip with your own [theme](#theming), add these sections to
the same configuration file.

```toml
[background]
kind = "video"
fps = 24

[background.video]
render = "native"
path = "/path/to/clip.mp4"
scale_mode = "fill"
speed = 100
```

Use MP4, WebM, MKV or GIF with a codec supported by your FFmpeg build.
`fill` crops to cover the screen, `fit` adds bars and `stretch` changes the
aspect ratio. Speed is a percentage from 10 to 400. The decoder uses two
reusable frame buffers and supports outputs up to 16 megapixels. Resizing
restarts the clip. Use **F4** to switch between the clip and ASCII effects.
If decoding fails, the controls stay available and the terminal reports the
error. The default `render = "ascii"` keeps the existing GIF renderer and
its palette, brightness and character settings.

## Arch Linux quick start (TTY)

Download `greetd-tuigreet-hinag6shi-bin-0.19.0-1-x86_64.pkg.tar.zst`
and `SHA256SUMS.txt` from [v0.19.0][release]. Run these commands in the
download directory. The package provides `greetd-tuigreet` and conflicts with
the distribution package because both install `/usr/bin/tuigreet`.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.19.0-1-x86_64.pkg.tar.zst
tuigreet --mock --background japan-fish
```

Mock mode lets you preview the interface without starting greetd.
To use the background at login, add `--background japan-fish` to your
existing tuigreet command in `/etc/greetd/config.toml`.
See [configuration](#configuration) for session settings.

## Try a background

```sh
tuigreet --mock --background doom
tuigreet --mock --background matrix
tuigreet --mock --background gif --video-path /path/to/animation.gif --video-color '#89b4fa'
```

[Animation settings](#background-animations) ·
[Linux binaries and source](#installing-tuigreet) ·
[Themes](#theming) · [Changelog](CHANGELOG.md)

## Usage

![Screenshot of tuigreet authentication interface](contrib/assets/screenshot.png)

The default configuration of tuigreet is quite minimal, visually speaking. It
only displays the authentication prompt and some minor information in the status
bar. You may additionally print your system's `/etc/issue` at the top of the
prompt with `--issue`, and the current date & time using `--time`. The time can
also be customized with the `--time-format` flag. It is also possible to include
a custom, one-line greeting message _instead of_ `/etc/issue` using the
`--greeting` flag.

### Final TTY release

Version 0.17.0 was the last TTY-only release. Use the keyboard to navigate.
Mouse input, the GPM relay and cursor settings have been removed.
Version 0.18.0 adds Wayland and retains TTY as the default.

### Prompt Customization

The initial prompt container will be 80 columns wide. You might want to change
this using the `--width` flag in the case you need more space, e.g., to account
for larger PAM challenge messages. Please refer to usage information (`--help`)
for more customization options. Various padding settings are available through
the `*-padding` options.

### Session Persistence

You can instruct `tuigreet` to remember the last username that successfully
opened a session with the `--remember` option (that way, the username field will
be pre-filled). Similarly, the command and session configuration can be retained
between runs with the `--remember-session` option (when using this, the `--cmd`
value is overridden by manual selections). You can also remember the selected
session per user with the `--remember-user-session` flag. In this case, the
selected session will only be saved on successful authentication.

You may change the command that will be executed after opening a session by
hitting `F2` and amending the command. Alternatively, you can list the
system-declared sessions (or custom ones) by hitting `F3`. Power options are
available through `F12`.

### Background animations

tuigreet can paint an animated backdrop behind the login form. Animations are
off by default and selected by name with `--background <name>`, or by setting
`kind` in the `[background]` section of your config file. The login form is
drawn on top of the animation and clears the cells it occupies, so the prompt
remains legible regardless of what the backdrop is doing.

Frame rate is configurable through `--background-fps`, and defaults to 30 FPS
while an animation is active (the UI otherwise ticks at the usual 2 FPS).
Setting `--background none` (or omitting the flag) disables the feature
entirely, in which case there is no per-frame cost.

The following animations are available out of the box:

- `doom` - The classic DOOM fire effect. Two parameters control the shape of the
  flames: `--doom-height` (decay control, 1–9, default `6`) makes flames taller
  at higher values, and `--doom-spread` (horizontal jitter, 0–4, default `2`)
  widens them. The three color bands are set together with
  `--doom-colors TOP,MIDDLE,BOTTOM`; each accepts `#RRGGBB`, `0xRRGGBB`, or any
  named color.
- `matrix` - Falling green digital rain. Stream length is set with
  `--matrix-length MIN,MAX` (rows, default `6,18`) and fall speed with
  `--matrix-speed MIN,MAX` (rows-per-frame, default `0.30,1.10`); the three
  color bands are set together with `--matrix-colors HEAD,BRIGHT,DIM`.
- `japan-fish` - Red and white fish swimming in a 39-second loop. Preview
  it with `tuigreet --mock --background japan-fish` or set `kind = "japan-fish"`
  in `[background]` to enable it at login.
- `new-year` (alias `2027`) - Golden digits, falling snow, twinkling fir trees
  and fireworks. Click the sky in Wayland to launch a burst. Try the
  [seasonal configuration](contrib/new-year.toml).
- `eyes` - Small procedurally shaded eyes appear at random unoccupied
  positions around the login form. Each opens, stays open for an independent
  random 8–16 seconds, closes, and is replaced at a different location when
  space permits. Each eye looks around independently.
  Preview with `tuigreet --mock --background eyes` or set `kind = "eyes"` in
  `[background]`. No image files or additional dependencies are required.
- `dragon` - A red-and-gold East Asian dragon with a narrow
  profile, swept mane, tapered scales, clawed legs and a feathery tail.
  Printable ASCII glyphs preserve the terminal background. It swims in from
  a random screen edge, banks through horizontal and vertical turns,
  and follows random waypoints. Its 80-link body follows the actual head trajectory at
  fixed arc-length intervals, without self-collisions or independently
  oscillating segments. Linear and angular acceleration are bounded. The login
  form stays masked and the artwork respects physical character-cell proportions. Preview
  with `tuigreet --mock --background dragon` or set `kind = "dragon"` in
  `[background]`. It occasionally leaves and re-enters from a new
  edge. No external files or audio required.
- `gif` (alias `video`) - Convert an animated GIF to colored ASCII. Set the
  file with `--video-path` or `background.video.path`.

You can also switch animations on the fly without restarting the greeter by
hitting `F4`. This opens a small menu listing every available animation plus a
`None` entry to disable the backdrop; selection rebuilds the active animation
with the configured options and frame rate. The hotkey is configurable through
`--kb-background` or the `background` field of the `[keybindings]` section, the
same way the existing F2/F3/F12 menus are configured.

#### GIF backgrounds

Preview a file with the same permissions the greeter will need at login.
Use an absolute path readable by the greeter account.

```sh
tuigreet --mock --background gif --video-path /path/to/animation.gif
```

For a muted blue silhouette, try this configuration. Omit `kind` to make the
file available through F4 without starting playback at login.

```toml
[background]
kind = "gif"
fps = 24

[background.video]
path = "/path/to/animation.gif"
scale_mode = "fill"
charset = " .:+=*#@"
color = "#729ac4"
brightness = -8
contrast = 130
speed = 85
invert = false
```

Each video setting has a matching CLI option, such as `--video-scale-mode fill`
or `--video-brightness=-8`. Use `--video-invert` to reverse the glyph order.

- `fit` centers the whole frame, `fill` crops the edges, and `stretch` uses
  every terminal cell. The default is `fit`.
- List single-cell characters from dark to bright. A leading space leaves
  shadows empty. Try `" #"` for a sharp silhouette or `" .:-=+*#%@"` for
  the default shading.
- `original` keeps GIF colors, `gray` uses grayscale, and a named color or
  `#RRGGBB` paints all glyphs in one color. A fixed color works well with
  inverted glyphs on dark terminals.
- Brightness (−100 to 100, default 0) and contrast (0 to 300%, default 100)
  adjust glyph selection. Speed (10 to 400%, default 100) scales GIF timing
  independently of the UI refresh rate. Frame delays have a 20 ms minimum.

The greeter caches sampled frames by file, terminal size and scale mode.
Changing colors, characters or speed reuses that cache. GIFs above 16 megapixels
or 64 MiB of sampled frames are skipped with a log warning. For long clips,
reduce the frame count to fit the budget (about four bytes per cell per frame).

## Installing Tuigreet

### Standalone Wayland build

Download the binary matching your architecture and the checksum file from
[0.19.0](https://github.com/hinag6shi/tuigreet/releases/tag/v0.19.0)
into a fresh directory. This example uses x86_64. Choose `aarch64`, `i686`
or `armv7` for other targets. The preview needs GNU libc, Wayland client
libraries, libxkbcommon and a monospace font. Font paths vary by distribution.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt &&
  chmod +x ./tuigreet-0.19.0-x86_64 &&
  ./tuigreet-0.19.0-x86_64 --graphics --mock --no-config --background eyes
```

The [Arch package](README.md#arch-linux-x86_64) upgrades the existing
`greetd-tuigreet-hinag6shi-bin` package in place. The command without
`--graphics` still uses the terminal backend. To roll back, reinstall the
verified 0.17.0 package with `pacman -U` and remove newer options.
The configuration examples live in the source repository.


### Standalone Linux binaries for stable TTY

Choose a file from [v0.19.0][release] using `uname -m`. The binaries use
GNU libc. On Arch Linux x86_64 you can also use the [pacman package](#arch-linux-quick-start-tty).

| Machine | Download |
| --- | --- |
| x86_64 (glibc 2.39+) | `tuigreet-0.19.0-x86_64` |
| aarch64 | `tuigreet-0.19.0-aarch64` |
| i686 | `tuigreet-0.19.0-i686` |
| armv7l (hard float) | `tuigreet-0.19.0-armv7` |

Download `SHA256SUMS.txt` alongside the executable. For example, on x86_64:

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
chmod +x tuigreet-0.19.0-x86_64
./tuigreet-0.19.0-x86_64 --mock --background japan-fish
```

### With Nix

```sh
nix run github:hinag6shi/tuigreet/v0.17.0 -- --mock --background japan-fish
```

### From source

For stable TTY, check out the release tag. Rustup reads the toolchain file in the checkout. See [Wayland preview](#wayland-preview) for graphical builds.

```sh
# Clone the repository and navigate to it
$ git clone --branch v0.19.0 https://github.com/hinag6shi/tuigreet && cd tuigreet

# Build in release mode
$ cargo build --release --locked

# You may then move it to somewhere you can use it. If on NixOS, refer to above
# steps instead of trying to copy the binary.
# $ mv target/release/tuigreet /usr/local/bin/tuigreet
# You can also use cargo to build and install from Git:
# $ cargo install --git https://github.com/hinag6shi/tuigreet --tag v0.19.0 --locked tuigreet
```

> [!NOTE]
> Cache directory must be created for `--remember*` features to work. The
> directory must be owned by the user running the greeter. This is handled
> automatically if using the NixOS module in Nixpkgs.

```bash
# If cache is missing or owned by the wrong user, you may run the following
# commands to create it, or to fix the permissions.
$ mkdir /var/cache/tuigreet
$ chown greeter:greeter /var/cache/tuigreet
$ chmod 0755 /var/cache/tuigreet
```

## Configuration

Edit `/etc/greetd/config.toml` and set the `command` setting to use `tuigreet`:

```toml
[terminal]
vt = 1

[default_session]
command = "tuigreet --cmd sway"
user = "greeter"
```

Please refer to [greetd's wiki](https://man.sr.ht/~kennylevinsen/greetd/) for
more information on setting up `greetd`.

### TOML Configuration

`tuigreet` supports TOML configuration files in addition to command-line
options. Each TOML file is limited to 1 MiB. Configuration files are loaded from:

1. `~/.config/tuigreet/config.toml` (user config)
2. `/etc/tuigreet/config.toml` (system config)
3. Custom path via `--config <path>`

Configuration priority: CLI args > environment variables > user config > system
config > defaults

#### Interface language

Set the language under `[general]` in your TOML file. Omit the key or use
`"auto"` to follow the system. The setting affects greeter translations
and the clock. It leaves the keyboard layout and desktop session unchanged.
Custom authentication prompts retain the wording supplied by PAM.

```toml
[general]
locale = "ru-RU"
```

Available translations include `ca-ES`, `de-DE`, `en-US`, `es-CL`, `fr-FR`,
`it-IT`, `pl-PL`, `pt-BR`, `ru-RU`, `tr-TR` and `uk-UA`. Short names such as
`ru` and system locale names such as `ru_RU.UTF-8` also work. Omit
`--no-config` when testing a configuration file.

#### Configuration Example

```toml
[display]
show_time = true
greeting = "Welcome to the system!"
align_greeting = "center"
issue = false

[layout]
width = 60
window_padding = 2
container_padding = 1
prompt_padding = 1

[layout.widgets]
time_position = "top"      # "top", "bottom", "default", "hidden"
status_position = "bottom" # "top", "bottom", "default", "hidden"

[remember]
username = true
session = false
user_session = true

[user_menu]
enabled = true
min_uid = 1000
max_uid = 60000

[secret]
mode = "characters"  # "hidden" or "characters"
characters = "*"

# `[display] asterisks = true|false` remains supported for compatibility but is
# deprecated. Migrate it to `secret.mode`; `secret.mode` wins if both are set.

[keybindings]
command = 2     # F2
sessions = 3    # F3
background = 4  # F4
power = 12      # F12

[background]
kind = "doom"        # or "none" to disable
fps = 30

[background.doom]
height = 6           # 1-9, taller flames at higher values
spread = 2           # 0-4, horizontal jitter
top_color = "#9F2707"
middle_color = "#C78F17"
bottom_color = "#FFFFFF"

[background.matrix]
head_color = "#CCFFCC"
bright_color = "#33FF66"
dim_color = "#006622"
min_length = 6
max_length = 18
min_speed = 0.30     # rows per frame
max_speed = 1.10
mutate_chance = 0.02 # per-cell glyph shimmer probability

[session]
sessions_dirs = ["/usr/share/wayland-sessions", "/usr/share/xsessions"]
xsessions_dirs = []
environments = []

[power]
use_setsid = false

[theme]
border = "white"
text = "green"
time = "blue"
container = "black"
title = "cyan"
greet = "yellow"
prompt = "magenta"
input = "white"
action = "bright-blue"
button = "bright-red"
```

#### Environment Variables

The following settings also support environment variables. The naming
convention is `TUIGREET_<SECTION>_<KEY>` for nested options, or `TUIGREET_<KEY>`
for top-level options:

```bash
# General configuration
export TUIGREET_DEBUG=true
export TUIGREET_LOG_FILE="/custom/path/tuigreet.log"

# Display options
export TUIGREET_TIME=true
export TUIGREET_TIME_FORMAT="%Y-%m-%d %H:%M"
export TUIGREET_GREETING="Welcome!"
export TUIGREET_ISSUE=false
export TUIGREET_ALIGN_GREETING=center  # left, center, right

# Layout configuration
export TUIGREET_WIDTH=80
export TUIGREET_WINDOW_PADDING=1
export TUIGREET_CONTAINER_PADDING=1
export TUIGREET_PROMPT_PADDING=1

# Widget positioning
export TUIGREET_TIME_POSITION=top      # default, top, bottom, hidden
export TUIGREET_STATUS_POSITION=bottom # default, top, bottom, hidden

# Remember options
export TUIGREET_REMEMBER=true
export TUIGREET_REMEMBER_SESSION=false
export TUIGREET_REMEMBER_USER_SESSION=true

# User menu configuration
export TUIGREET_USER_MENU=true
export TUIGREET_USER_MENU_MIN_UID=1000
export TUIGREET_USER_MENU_MAX_UID=60000

# Secret display
export TUIGREET_SECRET_MODE=characters  # hidden, characters
export TUIGREET_SECRET_CHARACTERS="●"

# Session configuration
export TUIGREET_SESSION_COMMAND="sway"
export TUIGREET_SESSIONS_DIRS="/usr/share/wayland-sessions:/custom/sessions"
export TUIGREET_XSESSIONS_DIRS="/usr/share/xsessions"
export TUIGREET_SESSION_WRAPPER="systemd-cat -t sway"
export TUIGREET_XSESSION_WRAPPER="startx"
export TUIGREET_ENVIRONMENTS="WAYLAND_DISPLAY:DISPLAY"

# Power options
export TUIGREET_POWER_USE_SETSID=false

# Keybindings (F-key numbers)
export TUIGREET_KB_COMMAND=2   # F2
export TUIGREET_KB_SESSIONS=3  # F3
export TUIGREET_KB_POWER=12    # F12

# Individual theme components
export TUIGREET_THEME_BORDER=white
export TUIGREET_THEME_TEXT=green
export TUIGREET_THEME_TIME=blue
export TUIGREET_THEME_CONTAINER=black
export TUIGREET_THEME_TITLE=cyan
export TUIGREET_THEME_GREET=yellow
export TUIGREET_THEME_PROMPT=magenta
export TUIGREET_THEME_INPUT=white
export TUIGREET_THEME_ACTION=bright-blue
export TUIGREET_THEME_BUTTON=bright-red

# Or use legacy theme format (semicolon-separated)
export TUIGREET_THEME="border=white;text=green;time=blue;container=black"
```

#### Hot Reload

The terminal greeter monitors its configuration files for changes. Restart
the Wayland preview to pick up edits.

#### Configuration Errors

tuigreet makes an effort to include detailed context with line numbers and
source code snippets to help identify and fix configuration issues. For example:

```plaintext
error[TOML001]: TOML parse error at line 2: extra `=`, expected nothing
  ┌─ config.toml:2:9
  │
2 │ width = = 123
  │         ^ extra `=`, expected nothing

error[TOML001]: TOML parse error at line 1: unclosed table, expected `]`
  ┌─ extra.toml:1:9
  │
1 │ [session
  │         ^ unclosed table, expected `]`

error[TOML001]: TOML parse error at line 2: key with no value, expected `=`
  ┌─ theme.toml:2:5
  │
2 │ key with space = true
  │     ^ key with no value, expected `=`
```

### Multi-monitor Support

On multi-monitor setups the Linux virtual console may span all connected
displays, leaving the greeter rendered across a larger-than-intended area.
tuigreet can resize the TTY to match the native resolution of a specific monitor
by reading connector information from `/sys/class/drm/` and applying the new
dimensions via `TIOCSWINSZ` before the TUI starts.

To see which connectors are available on your system, run:

```sh
tuigreet --list-outputs
```

Then declare the target display in your config. Mark one output `primary = true`
to use it for sizing; if none is marked primary the first enabled entry is used.
Disable any outputs you do not want to affect sizing with `enabled = false`:

```toml
[[outputs]]
connector = "DP-1"
primary = true

[[outputs]]
connector = "HDMI-A-1"
enabled = false
```

If you already know the exact character-cell dimensions you want (e.g. from a
fixed font size), you can bypass the DRM detection entirely with an explicit
override. Both `cols` and `rows` must be provided together:

```toml
[terminal]
cols = 237
rows = 52
```

Explicit `cols` and `rows` take precedence over `[[outputs]]` when both are set.

Alternatively specify the **actual** size of a terminal character cell in
physical pixels. With a configured DRM output this computes the grid by
integer division of its native resolution, even when the TTY reports no pixel
size. These values also correct the aspect ratio of Eyes, Dragon, GIF and Japan Fish.

```toml
[terminal]
cell_width_px = 8
cell_height_px = 16

[[outputs]]
connector = "DP-1"
primary = true
```

A 1920×1080 display with actual 8×16 pixel cells gives 240×67 characters;
actual 6×12 cells give 320×90. Use both cell dimensions (1–128). Without a DRM
output, only the artwork proportions are affected; an explicit cols/rows
pair still overrides grid sizing. Without a cell pair, artwork assumes 2:1
height-to-width as before. Configure a smaller console font (`setfont`, or the
terminal emulator's font setting) separately to obtain a genuinely denser
ASCII grid. This setting does not change font glyphs, framebuffer resolution,
or physical display mode. Fire, Matrix and Eyes already use the full actual
cell grid. GIF sampling uses that grid and is bounded by the existing cache
budget; Japan Fish has a built-in 90×38 source so a larger grid cannot restore
missing source detail. Render scheduling skips missed ticks rather than
rushing to catch up on a larger or slow terminal.

### Sessions

The available sessions are fetched from `desktop` files in
`/usr/share/xsessions` and `/usr/share/wayland-sessions`. If you want to provide
custom directories, you can set the `--sessions` arguments with a
colon-separated list of directories for `tuigreet` to fetch session definitions
some other place.

#### Desktop environments

`greetd` only accepts environment-less commands to be used to start a session.
Therefore, if your desktop environment requires either arguments or environment
variables, you will need to create a wrapper script and refer to it in an
appropriate desktop file.

For example, to run X11 Gnome, you may need to start it through `startx` and
configure your `~/.xinitrc` (or an external `xinitrc` with a wrapper script):

```plaintext
exec gnome-session
```

To run Wayland Gnome, you would need to create a wrapper script akin to the
following:

```bash
XDG_SESSION_TYPE=wayland dbus-run-session gnome-session
```

Then refer to your wrapper script in a custom desktop file (in a directory
declared with the `-s/--sessions` option):

```plaintext
Name=Wayland Gnome
Exec=/path/to/my/wrapper.sh
```

#### Common wrappers

Two options allows you to automatically wrap run commands around sessions
started from desktop files, depending on whether they come
`/usr/share/wayland-sessions` or `/usr/share/xsessions`: `--sessions-wrapper`
and `--xsessions-wrapper`. With this, you can prepend another command on front
of the sessions you run to set up the required environment to run these kinds of
sessions.

By default, unless you change it, all X11 sessions (those picked up from
`/usr/share/xsessions`) are prepended with `startx /usr/bin/env`, so the X11
server is started properly.

### Power management

Four power actions are possible from `tuigreet`: shutting down (through
`shutdown -h now`), rebooting (with `shutdown -r now`), suspending (with
`loginctl suspend`) and hibernating (with `loginctl hibernate`) the machine.
This requires that those commands be executable by regular users, which is not
the case on some distros. `loginctl` is provided by both systemd and elogind, so
the suspend and hibernate defaults work on non-systemd distributions as well.

To alleviate this, there are options to customize the commands that are run:
`--power-shutdown`, `--power-reboot`, `--power-suspend` and `--power-hibernate`.
The provided commands must be non-interactive, meaning they will not be able to
print anything or prompt for anything. If you need to use `sudo` or `doas`, they
will need to be configured to run passwordless for those specific commands.

An example for `/etc/greetd/config.toml`:

```toml
[default_session]
command = "tuigreet --power-shutdown 'sudo systemctl poweroff'"
```

> [!NOTE]
> By default, all commands are prefixed with `setsid` to completely detach the
> command from our TTY. If you would prefer to run the commands as is, or if
> `setsid` does not exist on your system, you can use `--power-no-setsid`.

### User menu

Optionally, a user can be selected from a menu instead of typing out their name,
with the `--user-menu` option, this will present all users returned by NSS at
the time `tuigreet` was run, with a UID within the acceptable range. The values
for the minimum and maximum UIDs are selected as follows, for each value:

- A user-provided value, through `--user-menu-min-uid` or `--user-menu-max-uid`;
- **Or**, the available values for `UID_MIN` or `UID_MAX` from
  `/etc/login.defs`;
- **Or**, hardcoded `1000` for minimum UID and `60000` for maximum UID.

### Theming

#### Panel frames and palettes (Wayland)

Try a [ready-made configuration](contrib/themes) from your checkout.

```sh
./target/debug/tuigreet --graphics --mock --config contrib/themes/custom.toml --background dragon
```

Swap `custom.toml` for `sakura.toml`, `lagoon.toml`, `ember.toml`,
`iris.toml` or `paper.toml`. Each file contains only UI settings. The
animation and video keep their original colors. Mix any preset with any
frame. Explicit colors override the preset. Omitting both preserves the
classic look.

```toml
[theme]
preset = "iris"
frame = "rounded"
border = "#b8a4ff"
container = "#161825"
button = "#91a5ff"
button_text = "#121523"
action = "#e3e7ff"
action_bg = "#282d44"
active = "#121523"
active_bg = "#bfc9ff"
selection = "#121523"
selection_bg = "#a6ebdf"

[theme.keys]
power = "#ff9889"
background = "#92ead3"
```

| Setting | Options |
| --- | --- |
| `preset` | `sakura`, `lagoon`, `ember`, `iris`, `paper` |
| `frame` | `plain`, `rounded`, `double`, `thick`, `dashed`, `ascii`, `corners`, `horizontal`, `vertical`, `none`, `custom` |
| `frame_chars` | With `frame = "custom"`, supply six single-cell glyphs such as `"◆◆◆◆─│"`. Order is top left, top right, bottom left, bottom right, horizontal, vertical. Invalid sets use the plain frame. |
| `button`, `button_text` | Keycap background and lettering |
| `[theme.keys]` | Individual keycap colors for `reset`, `command`, `session`, `power` and `background` |
| `action`, `action_bg` | Button caption and its background |
| `active`, `active_bg` | Caption of the open menu |
| `selection`, `selection_bg` | Selected menu row |

Use [custom.toml](contrib/themes/custom.toml) for a complete example.
The legacy `--theme` option replaces the TOML theme when supplied.

#### Neon glow

Wayland can add a soft halo in each glyph's foreground color. Try
[neon.toml](contrib/themes/neon.toml) with eyes or add the following
section to your config.

```toml
[theme.glow]
ui = 45
background = 75
radius = 7
```

`ui` controls the form and status rows. `background` controls ASCII
animations. Both accept 0–100 and default to 0 (off). Set `ui = 0` to
keep the form sharp without a halo. The radius accepts 1–12, defaults
to 7 and scales with the font (10 is one cell wide). Larger halos cost
more to draw, especially in dense animations. Video pixels and TTY
output are unaffected.

#### Free-form panel outline (Wayland preview)

Draw a closed path in your own TOML. Coordinates range from 0 to 1000 on
both axes. The origin is at the top left. X increases to the right and Y
increases downwards. The path scales with the form and menus.

```toml
[theme.shape]
padding = [6, 2]
stroke = 2
path = [
  [70, 140], [290, 140], [340, 0, 410, 0], [590, 0],
  [660, 0, 710, 140], [930, 140], [1000, 140, 1000, 860, 930, 860],
  [710, 860], [670, 1000, 580, 1000], [420, 1000],
  [330, 1000, 290, 860], [70, 860], [0, 860, 0, 140, 70, 140]
]
```

Start with `[x, y]`. Add up to 127 segments. The last point connects to the
first automatically.

| Segment | Coordinates |
| --- | --- |
| Straight line | `[x, y]` |
| Quadratic Bézier | `[control_x, control_y, x, y]` |
| Cubic Bézier | `[control1_x, control1_y, control2_x, control2_y, x, y]` |

`padding` reserves horizontal and vertical space around the text in
character cells (default `[5, 1]`, maximum `[32, 16]`). On small screens
the space shrinks. Keep the outline outside the rectangular text area,
which stays opaque to protect labels and inputs. `stroke` is 0–8 logical
pixels. Use 0 for fill only. Colors come from `theme.border` and
`theme.container`. Omit the shape section to use the normal glyph frame.
Terminal mode always uses the glyph frame.

#### Command-line colors

[in the ratatui repository]: https://github.com/ratatui/ratatui/blob/main/ratatui-core/src/style/color.rs

A theme specification can be given through the `--theme` argument to control
some of the colors used to draw the UI. This specification string must have the
following format: `component1=color;component2=color[;...]` where the component
is one of the value listed in the table below, and the color is a valid ANSI
color name as listed [in the ratatui repository].

Mind that the specification string include semicolons, which are command
delimiters in most shells, hence, you should enclose it in single-quotes so it
is considered a single argument instead.

Please note that we can only render colors as supported by the running terminal.
In the case of the Linux virtual console, those colors might not look as good as
one may think. Your mileage may vary.

<!-- markdownlint-disable MD013 -->

| Component name | Description                                                                        |
| -------------- | ---------------------------------------------------------------------------------- |
| text           | Base text color other than those specified below                                   |
| time           | Color of the date and time. If unspecified, falls back to `text`                   |
| container      | Background color for the centered containers used throughout the app               |
| border         | Color of the borders of those containers                                           |
| title          | Color of the containers' titles. If unspecified, falls back to `border`            |
| greet          | Color of the issue of greeting message. If unspecified, falls back to `text`       |
| prompt         | Color of the prompt ("Username:", etc.)                                            |
| input          | Color of user input feedback                                                       |
| action         | Color of the actions displayed at the bottom of the screen                         |
| button         | Color of the keybindings for those actions. If unspecified, falls back to `action` |

<!-- markdownlint-enable MD013 -->

Below is a screenshot of the greeter with the following theme applied:

```plaintext
`border=magenta;text=cyan;prompt=green;time=red;action=blue;button=yellow;container=black;input=red`:
```

Which results in the following:

![Screenshot of tuigreet](contrib/assets/screenshot-themed.png)

### Visual mock-up mode

For previewing themes, animations, or layout changes without a running greetd,
pass `--mock`. tuigreet will run as normal, but emulate auth flow locally.

```sh
tuigreet --mock
```

`GREETD_SOCK` does not need to be set in this mode.

## Running the tests

With Cage, Python 3, wtype and the default font installed, exercise the
release binary in a private headless compositor. A temporary protocol server
checks a rejected password, retry, second challenge, session command and exit.

```sh
cargo build --locked --release --features graphics -p tuigreet
python3 contrib/tests/wayland-login.py target/release/tuigreet
```


Run both build configurations from the workspace root.

```sh
export LANG=en_US.UTF-8 LANGUAGE=en_US
cargo test --locked --workspace
cargo test --locked --workspace --features graphics
cargo clippy --locked --workspace --all-targets --features graphics -- -D warnings
```


Tests from the default features should run without any special consideration by
running `cargo test`.

If you intend to run the whole test suite, you will need to perform some setup.
One of our features uses NSS to list and filter existing users on the system,
and in order not to rely on actual users being created on the host, we use
[libnss_wrapper](https://cwrap.org/nss_wrapper.html) to mock responses from NSS.
Without this, the tests would use the real user list from your system and
probably fail because it cannot find the one it looks for.

<!--markdownlint-disable MD013-->

```bash
# After installing `libnss_wrapper` on your system (or compiling it to get the`.so`)
# you can run those specific tests as such:
$ export NSS_WRAPPER_PASSWD=contrib/fixtures/passwd
$ export NSS_WRAPPER_GROUP=contrib/fixtures/group
$ LD_PRELOAD=/path/to/libnss_wrapper.so cargo test --features nsswrapper nsswrapper_ # to run those tests specifically
$ LD_PRELOAD=/path/to/libnss_wrapper.so cargo test --all-features # to run the whole test suite
```

<!--markdownlint-enable MD013-->

## Release automation

Pull requests and pushes to `master` run Rust checks. The **Linux release**
workflow builds four GNU/Linux executables and the Arch Linux x86_64 package.
Run it manually on a branch to download test artifacts from Actions.

For a release, update the workspace version, lockfile, download examples and
changelog. Stable tags such as `v0.19.0` publish both backends in one package.
Alpha tags such as `v0.18.0-alpha.1` publish a prerelease. After the checks and all
builds pass, the workflow publishes the artifacts and `SHA256SUMS.txt`.
If publication is interrupted, run **Linux release** manually on the existing
tag. Pass the successful run ID to **Publish existing Linux build** on master.
It checks the commit against the version tag before completing a draft.
