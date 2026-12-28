# window — usage
English | [Español](../es/03-usage.md)

## Run
From the repository: `cd /home/x/github/corvnox/window && cargo run --release`. Build once: `cargo build --release && ./target/release/window`. Wayland: `WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window`. `window` loads TOML config and spawns `$SHELL` (fallback `/bin/sh`) with `initial_cols`/`initial_rows` (default 120x36 cells at 8x16 px plus padding). DPI scales cell metrics, padding and chrome; resize updates each pane grid.

## Configuration
TOML at `$XDG_CONFIG_HOME/corvnox/window.conf` or `$HOME/.config/corvnox/window.conf`. Missing files use defaults; unknown keys, invalid values/colors/enums/skin ids fail startup with `config: ...`. Live reload polls every ~500 ms and keeps the last good config on errors. Top-level keys: `cell_width`/`cell_height` 1..=256, `padding` 0..=1024 (default 10), `initial_cols` 1..=4096, `initial_rows` 1..=2048, `title`, `scrollback_lines` 0..=1_000_000, `opacity` 0.2..=1.0. `[ui]` accepts `tab_bar_height` 0..=512, `pane_gap` 0..=128, `pane_border`/`focus_border` 0..=64, `focus_ring` (default false; true enables the active-pane ring), `tab_indicator` and `tab_width` 1..=4096. `pane_border = 0` and `focus_ring = false` (defaults) hide all pane outlines.

```toml
titlebar_mode = "custom" # native | custom | hidden
[font]
size = 12                # 6..=128 (default 12)
use_system = true        # false keeps bitmap font
family = "JetBrains Mono"  # optional family/filename match
path = "/usr/share/fonts/TTF/DejaVuSansMono.ttf" # TTF/OTF/TTC, wins
[ui]
skin = "kitty"           # built-in id or custom skins/<id>.toml
focus_ring = false       # true enables the active-pane focus ring
pane_border = 0          # 0 = no pane outline (default)
[ui.modules]             # omitted entries inherit skin defaults
menu_bar = true
status_bar = true
sidebar = false
[theme]
preset = "berlin"        # berlin (default) | london (light) | dracula | solarized-dark
background = "#000000"   # overrides win over the preset
focus = "#ffffff"
```

Font selection prefers `[font].path` (TTF/OTF/TTC), then `[font].family` (case-insensitive filename/family match), then system discovery; unset, unmatched or unloadable values fall back to system discovery. Theme tokens: `background`, `foreground`, `cursor`, `ui_background`, `ui_foreground`, `border`, `focus`, `selection_bg`, `selection_fg` (`#rrggbb`). Schema: [Specification](01-specification.md).

## Skins and custom skins
The four built-ins (`macos-terminal`, `iterm2`, `kitty`, `powershell`) remain the base profiles and register first. Custom skins are declarative `*.toml` files under `$XDG_CONFIG_HOME/corvnox/skins` (or `$HOME/.config/corvnox/skins`), loaded at startup: top-level regular `*.toml` only (no recursion/symlinks), sorted, max 64 files of 64 KiB each. Invalid, duplicate, oversized or unreadable files are skipped with a warning and never panic; built-in names cannot be overridden (duplicates rejected).

```toml
name = "aurora"          # required [a-z0-9_-], 1..=64, alnum ends
label = "Aurora"         # optional; omitted keys inherit kitty defaults
menu_enabled = true      # optional module flag
menu_labels = ["File", "Edit", "Help"] # unknown headings are skipped
[titlebar]
height = 36
[titlebar.controls]
side = "left"            # left | right
style = "glyphs"         # traffic-lights | glyphs | dots
[tabs]
style = "kitty-compact"  # mac-rounded | iterm-flat | kitty-compact | windows-slanted
accent = "bottom"        # none | top | bottom/line | dot
```

All tables use `serde(default, deny_unknown_fields)`: omitted titlebar, controls, tabs, spacing (`padding`, `pane_gap`, `pane_border`, `focus_border`, `corner_radius`), module flags and menu_labels inherit kitty. Style strings accept `corvnox_skins` aliases (trimmed, case-insensitive). Validation rejects empty/oversized names, labels or menu labels, control characters, zero dimensions/borders, dimensions over 4096, `title_scale` over 16, `max_width < min_width` and `focus_border < pane_border`. Select a custom skin with `[ui] skin = "aurora"`; an unknown name logs a warning and falls back to `kitty` without crashing. Cycling (`Ctrl+Alt+]`/`[`, menus, settings modal, palette) walks built-ins then custom skins. `[ui] tab_indicator` optionally overrides the active-tab indicator (`none`, `top`, `bottom`/`line`, `dot`; omitted inherits the skin). `[ui.modules]` pins `titlebar`, `tab_bar`, `menu_bar`, `status_bar`, `sidebar`; `titlebar_mode = "custom"` draws skin controls (traffic lights left on macOS/iTerm2, glyphs right on kitty/PowerShell); `opacity` is best-effort.

## Images, shortcuts and smoke
Kitty graphics (`\x1b_G...`, incl. `kitten icat`), Sixel (`\x1bP...q...\x1b\\`) and iTerm2 OSC 1337 `File=...` PNGs decode locally via `corvnox-graphics`, composite under text and stay quota-bounded; Kitty replies return to the PTY. The menu bar is actionable; the sidebar lists tabs, skin and modules; the status bar shows grid/panes/tabs/skin. Palette: type, arrows, enter, esc. Settings: up/down, left/right or +/- adjust, space toggle/cycle, enter apply in memory, esc cancel.

| Keys | Action |
|---|---|
| `Ctrl+Shift+T` / `W` | New / close tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab |
| `Ctrl+Shift+C` / `V` | Copy selection-or-screen / paste |
| `Ctrl+Shift+D` / `E` / `X` | Split vertical / horizontal / close pane |
| `Ctrl+Shift+]` / `[` | Focus next / previous pane |
| `Ctrl+Shift+=` / `-` / `0` | Zoom in / out / reset |
| `Ctrl+Shift+P` / `,` | Command palette / settings |
| `Ctrl+Alt+]` / `[` | Next / previous skin |
| `Ctrl+Alt+T/M/S/B/H` | Toggle tab/menu/status/sidebar/titlebar modules |
| `F11` / `Ctrl+Shift+Q` | Fullscreen / quit |

`WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke` prints `WINDOW_SMOKE_OK frames=2` (10 s). `window [--smoke] [--help] [--version]`. `config: ...` = invalid TOML/range/color/enum/skin id; `graphics: request adapter` = no Vulkan/GLES adapter; `window: ...` = winit cannot reach Wayland/X11. Settings apply in memory; persisting to `window.conf` and AT-SPI remain pending.
