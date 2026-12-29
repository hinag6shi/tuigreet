# tuigreet

A terminal login screen for [greetd] with animated ASCII backgrounds.
Pick a session, switch backgrounds with **F4**, or turn your own GIF into
a looping backdrop. The login form clears the cells behind it as you type.

[greetd]: https://git.sr.ht/~kennylevinsen/greetd
[release]: https://github.com/hinag6shi/tuigreet/releases/tag/v0.15.0

## Arch Linux quick start

Download `greetd-tuigreet-hinag6shi-bin-0.15.0-1-x86_64.pkg.tar.zst`
and `SHA256SUMS.txt` from [v0.15.0][release]. Run these commands in the
download directory. The package provides `greetd-tuigreet` and conflicts with
the distribution package because both install `/usr/bin/tuigreet`.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo pacman -U ./greetd-tuigreet-hinag6shi-bin-0.15.0-1-x86_64.pkg.tar.zst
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

### Mouse controls

In terminals with mouse reporting, click a status bar action to open its menu
or click the empty user selector when the user menu is enabled. Scroll to move
the selection, left-click a row to choose it, and right-click to go back.
Power actions require Enter after selection. These controls work with any
background, including no background. Eyes and Dragon also follow the pointer.

#### Mouse support on Linux virtual consoles (TTY)

When greetd starts tuigreet on a Linux virtual console, GPM (General Purpose
Mouse) sends movement, clicks, and scrolling to tuigreet through
`/dev/gpmctl`. Tuigreet draws the pointer and handles the menus. Terminal
emulators with mouse reporting work without GPM.

On Arch Linux, install GPM and start it now and at boot.

```sh
sudo pacman -S --needed gpm
sudo systemctl enable --now gpm.service
```

At the next login screen, move the mouse to reveal the pointer. If it stays
hidden, check that `systemctl is-active gpm.service` prints `active` and that
`test -S /dev/gpmctl && echo ready` prints `ready`. Tuigreet listens only
on its own virtual console. The greeter user does not need to join the
`input` group. Keyboard controls remain available if GPM is unavailable.

#### GPM rejects the greeter connection

If dragging selects console text and Eyes ignores the pointer, check
`journalctl -b -u gpm.service` for `Failed gpm connect attempt`. GPM can
reject a greeter that does not own its VT, even when the daemon is active.

For systemd hosts, [the optional relay](contrib/gpm/README.md) subscribes
on behalf of the active greeter. It requires a build with relay support.

#### Cursor appearance

To customize the pointer, edit the `[terminal]` section of your tuigreet config.

```toml
[terminal]
mouse_cursor = "diamond" # circle (default), diamond, square, arrow, cross, custom, invert, off
mouse_speed = 160       # GPM only, 100 by default, range 25–400 percent
mouse_hide_ms = 2500    # 0 keeps the pointer visible until a key is pressed
```

Speed takes effect when the greeter starts. At 160%, ten cells of GPM motion
move the pointer sixteen cells. Single vertical steps stay at one row even
at higher speeds. On the console, the pointer snaps to a bottom button
when it reaches the empty padding directly below it. Terminal emulators
use their own pointer speed.

The diamond covers five columns and three rows. To draw your own pointer,
replace the `mouse_cursor` line in `[terminal]` with the following lines.

```toml
mouse_cursor = "custom"
mouse_art = [
  ' ▲ ',
  '◀*▶',
  ' ▼ ',
]
```

Use equal-length rows with printable ASCII or `▲▼◀▶◄►↑↓←→`.
Use up to 15 columns and an odd number of rows up to 9. Spaces are transparent.
The click position is the center character, or the left of the two middle
characters for even widths. It must be visible. For a compact pointer try
`mouse_art = ["<>"]` or `mouse_art = ["^(v.v)"]`.

The default ring preserves the cell background. If your console font lacks a
glyph, use `cross` for an ASCII pointer. Setting `mouse_cursor = "off"` skips
the GPM connection when tuigreet starts and leaves the system service running.
The cursor appears on the first mouse event and hides on keyboard input.
To preview the software cursor in a terminal emulator, set an explicit style
in a config file and run `tuigreet --mock --config ./preview.toml --background eyes`.
The emulator may also display its own pointer.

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
- `eyes` - Small procedurally shaded eyes appear at random unoccupied
  positions around the login form. Each opens, stays open for an independent
  random 8–16 seconds, closes, and is replaced at a different location when
  space permits. Left-click a visible eye to close it early. All eyes track terminal mouse motion; pupils dilate smoothly
  in proportion to cursor proximity.
  Preview with `tuigreet --mock --background eyes` or set `kind = "eyes"` in
  `[background]`. Without mouse events the eyes look around on their own. No image files or additional dependencies are required.
- `dragon` - A red-and-gold East Asian dragon with a narrow
  profile, swept mane, tapered scales, clawed legs and a feathery tail.
  Printable ASCII glyphs preserve the terminal background. It swims in from
  a random screen edge, banks through horizontal and vertical turns,
  and stops just short of the mouse
  pointer. Its 80-link body follows the actual head trajectory at
  fixed arc-length intervals, without self-collisions or independently
  oscillating segments. Linear and angular acceleration are bounded. The login
  form stays masked and the artwork respects physical character-cell proportions. Preview
  with `tuigreet --mock --background dragon` or set `kind = "dragon"` in
  `[background]`. Without mouse events, it
  swims to random waypoints and occasionally leaves and re-enters from a new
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

### Standalone Linux binaries

Choose a file from [v0.15.0][release] using `uname -m`. The binaries use
GNU libc. On Arch Linux x86_64 you can also use the [pacman package](#arch-linux-quick-start).

| Machine | Download |
| --- | --- |
| x86_64 (glibc 2.39+) | `tuigreet-0.15.0-x86_64` |
| aarch64 | `tuigreet-0.15.0-aarch64` |
| i686 | `tuigreet-0.15.0-i686` |
| armv7l (hard float) | `tuigreet-0.15.0-armv7` |

Download `SHA256SUMS.txt` alongside the executable. For example, on x86_64:

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
chmod +x tuigreet-0.15.0-x86_64
./tuigreet-0.15.0-x86_64 --mock --background japan-fish
```

### With Nix

```sh
nix run github:hinag6shi/tuigreet/v0.15.0 -- --mock --background japan-fish
```

### From source

Building Tuigreet from source requires an installation of Rust's stable
toolchain. Currently 1.95 and above is required. You may use the Nix devshell
provided by the repository, or install it using something like `rustup`.

```sh
# Clone the repository and navigate to it
$ git clone https://github.com/hinag6shi/tuigreet && cd tuigreet

# Build in release mode
$ cargo build --release --locked

# You may then move it to somewhere you can use it. If on NixOS, refer to above
# steps instead of trying to copy the binary.
# $ mv target/release/tuigreet /usr/local/bin/tuigreet
# You can also use cargo to build and install from Git:
# $ cargo install --git https://github.com/hinag6shi/tuigreet --locked tuigreet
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
options. Configuration files are loaded from:

1. `~/.config/tuigreet/config.toml` (user config)
2. `/etc/tuigreet/config.toml` (system config)
3. Custom path via `--config <path>`

Configuration priority: CLI args > environment variables > user config > system
config > defaults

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

All configuration options can also be set via environment variables. The naming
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

Configuration files are automatically monitored for changes and hot-reloaded
when modified. This allows you to adjust settings without restarting the
greeter.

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
changelog. Push a matching tag such as `v0.15.0`. After the checks and all
builds pass, the workflow publishes the artifacts and `SHA256SUMS.txt`.
If publication is interrupted, run **Linux release** manually on the existing
tag. Pass the successful run ID to **Publish existing Linux build** on master.
It checks the commit against the version tag before completing a draft.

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
