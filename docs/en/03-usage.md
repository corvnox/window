# window — usage

English | [Español](../es/03-usage.md)

## Run

From the repository: `cd /home/x/github/corvnox/window && cargo run --release`.
Build once: `cargo build --release && ./target/release/window`.
Wayland: `WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window`.

`window` loads its TOML config and spawns `$SHELL` (fallback `/bin/sh`) with
the configured title and initial size from `initial_cols`/`initial_rows`
(default 120x36 cells at 8x16 px, plus padding). DPI scales cell metrics,
padding and chrome; resize updates each pane's PTY/kernel grid.

## Configuration

TOML at `$XDG_CONFIG_HOME/corvnox/window.conf` or
`$HOME/.config/corvnox/window.conf`. Missing files use defaults. Unknown keys,
invalid values/colors/enums/skins fail startup with `config: ...`. Live reload
polls every ~500 ms and keeps the last good config on errors.

```toml
cell_width = 8           # logical px, 1..=256 (fallback cell)
cell_height = 16         # logical px, 1..=256
padding = 0              # logical px, 0..=1024
initial_cols = 120       # 1..=4096
initial_rows = 36        # 1..=2048
title = "Corvnox Terminal"
scrollback_lines = 10000 # 0..=1000000
titlebar_mode = "custom" # native | custom | hidden
opacity = 1.0            # 0.2..=1.0
[font]
size = 16                # logical px, 6..=128
use_system = true        # local `fonts` engine; false keeps bitmap
[ui]
skin = "kitty"           # macos-terminal | iterm2 | kitty | powershell
tab_bar_height = 28      # 0..=512 (0 hides strip)
pane_gap = 2             # 0..=128
pane_border = 1          # 0..=64
focus_border = 2         # 0..=64
tab_width = 180          # 1..=4096
[ui.modules]             # omitted entries inherit the skin defaults
menu_bar = false
status_bar = false
sidebar = false
[theme]
preset = "default"       # default | dracula | solarized-dark | light
background = "#0c0c0c"   # overrides win over the preset
focus = "#4fa3ff"
```

Theme tokens: `background`, `foreground`, `cursor`, `ui_background`,
`ui_foreground`, `border`, `focus`, `selection_bg`, `selection_fg` (`#rrggbb`).
Skins change titlebar controls/layout, tab style, menu entries and default
modules; `[ui.modules]` pins `titlebar`, `tab_bar`, `menu_bar`, `status_bar`,
`sidebar` on/off (`None` inherits). `titlebar_mode = "custom"` draws the skin
titlebar (traffic lights left on macOS/iTerm2, glyph controls right on
kitty/PowerShell). `opacity` is best-effort; unsupported compositors stay
opaque. Schema docs: [Specification](01-specification.md).

## Images and menus

Terminal image protocols work locally with no external crates: Kitty graphics
(`\x1b_G...`, including `kitten icat`), Sixel (`\x1bP...q...\x1b\\`) and
iTerm2 OSC 1337 `File=...` PNGs are decoded by `corvnox-graphics`, placed in
cells and composited under text; Kitty query replies are written back to the
PTY. Quotas bound size/count/memory. The optional menu bar is actionable
(click an entry to run its command); the sidebar lists tabs, skin and attached
modules; the status bar shows grid/panes/tabs/skin.

## Shortcuts

Palette: type to filter, arrows, enter, esc. Settings: up/down select,
left/right or +/- adjust, space toggle/cycle, enter apply in memory, esc cancel.

| Keys | Action |
|---|---|
| `Ctrl+Shift+T` / `Ctrl+Shift+W` | New / close tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab |
| `Ctrl+Shift+C` / `Ctrl+Shift+V` | Copy selection-or-screen / paste |
| `Ctrl+Shift+D` / `Ctrl+Shift+E` | Vertical / horizontal split |
| `Ctrl+Shift+X` | Close focused pane |
| `Ctrl+Shift+]` / `Ctrl+Shift+[` | Focus next / previous pane |
| `Ctrl+Shift+=` / `-` / `0` | Zoom in / out / reset |
| `Ctrl+Shift+P` / `Ctrl+Shift+,` | Command palette / settings |
| `Ctrl+Alt+]` / `Ctrl+Alt+[` | Next / previous skin |
| `Ctrl+Alt+T` / `M` / `S` / `B` / `H` | Toggle tab/menu/status/sidebar/titlebar modules |
| `F11` / `Ctrl+Shift+Q` | Fullscreen / quit |

## Smoke check and troubleshooting

`WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke`
prints `WINDOW_SMOKE_OK frames=2` (10-second timeout). `window [--smoke]
[--help] [--version]`. `config: ...` = invalid TOML/range/color/enum/skin;
`graphics: request adapter` = no Vulkan/GLES adapter; `window: ...` = winit
cannot reach Wayland/X11. Settings apply in memory; persisting to
`window.conf` and the AT-SPI adapter remain pending.
