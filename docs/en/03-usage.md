# window — usage
English | [Español](../es/03-usage.md)

## Run
From the repository: `cd /home/x/github/corvnox/window && cargo run --release`. Build once: `cargo build --release && ./target/release/window`. Pass `--config <path>` (or `--config=<path>`) to load and watch a specific TOML file; otherwise `$XDG_CONFIG_HOME/corvnox/window.conf` or `$HOME/.config/corvnox/window.conf` is used. Wayland: `WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window`. `window` spawns `$SHELL` (fallback `/bin/sh`) with `initial_cols`/`initial_rows` (default 120x36 cells at 8x16 px plus padding). DPI scales cell metrics, padding and chrome; resize updates each pane grid.

## Configuration
TOML at the default path or `--config <path>`. Missing files use defaults; unknown keys, invalid values/colors/enums/skin ids fail startup with `config: ...`. Live reload polls every ~500 ms and keeps the last good config on errors. Top-level keys: `cell_width`/`cell_height` 1..=256, `padding` 0..=1024 (default 10), `initial_cols` 1..=4096, `initial_rows` 1..=2048, `title`, `scrollback_lines` 0..=1_000_000, `opacity` 0.2..=1.0. `[ui]` accepts `tab_bar_height` 0..=512 (default 36), `pane_gap` 0..=128, `pane_border`/`focus_border` 0..=64, `focus_ring` (default false; true enables the active-pane ring), `tab_indicator` and `tab_width` 1..=4096. `pane_border = 0` and `focus_ring = false` (defaults) hide all pane outlines.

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
[clipboard]
osc52_write = false      # opt in to bounded OSC 52 writes (c/p only, 1 MiB cap)
osc52_read = false       # opt in to empty read replies; never sends clipboard text
copy_on_select = false   # copy a finished drag selection automatically
right_click_paste = false # right click pastes directly (still paste-protected)
```
[ui.scrollbar]
mode = "line"           # hidden (wheel/touchpad only) | line (default) | bar
line_width = 2          # logical px for line mode (1..=16)
bar_width = 12          # logical px for bar mode (3..=64)
margin = 2              # logical px from pane edge (0..=64)
min_thumb = 24          # logical px minimum thumb (4..=256)

Font selection prefers `[font].path` (TTF/OTF/TTC), then `[font].family` (case-insensitive filename/family match), then system discovery; unset, unmatched or unloadable values fall back to system discovery. Theme tokens: `background`, `foreground`, `cursor`, `ui_background`, `ui_foreground`, `border`, `focus`, `selection_bg`, `selection_fg` (`#rrggbb`). Schema: [Specification](01-specification.md). Committing the settings modal (`Enter`) writes the validated TOML atomically back to the active config path (sibling temp file + rename, parent directories created, 0600 on Unix); failures keep the last good file and log a warning, and no write happens when no config path is set. Cycling shortcuts for skins/modules/titlebar remain memory-only unless committed through settings.

## Clipboard, paste and kernel events
OSC 52 writes are denied by default. With `osc52_write = true` only selections `c`/`p` are accepted; payloads use strict base64 with a 1 MiB decoded cap, invalid UTF-8 is rejected, and control/bidi characters are stripped before writing through the system clipboard. OSC 52 reads never leak clipboard contents: no reply by default; `osc52_read = true` replies with an explicitly empty selection. Clipboard pastes are checked before reaching the PTY regardless of bracketed paste: CR/LF, control characters or more than 256 KiB trigger a "Paste protection" modal (`Enter`/`y` confirms, `Esc`/`n` cancels); single-line printable text pastes directly. Right click opens the themed Copy/Paste/Select screen context menu; `right_click_paste = true` pastes directly instead, still through paste protection and only when terminal mouse reporting is off. `copy_on_select = true` copies completed drag selections. Kernel events update bounded state: sanitized tab titles (window/custom titlebar refreshed), per-pane cwd, bell attention (`request_user_attention` + status), notifications shown only in the status bar, OSC 9;4 progress (state `0` clears), OSC 133 shell mark/exit code and validated OSC 8 hyperlinks stored without auto-open. The status bar and accessibility status expose cwd, progress, bell, notes and exit codes without changing layout. Tab labels use `[ui.tabs].font_size`; `padding_x`/`padding_y` inset the tab slots from the strip edges (also configurable in the settings modal). Mouse wheel/touchpad scroll the viewport naturally in every mode (`[ui.scrollbar] mode = "hidden"` hides the bar entirely); the default minimal 2 px `line` (thumb only, no visible track) and optional `bar` are draggable, take sizes from `[ui.scrollbar]`, and derive colors from the active theme; scrolling works when the active pane is not in mouse-reporting mode and not on the alternate screen; scrollback rows render from kernel history with the active theme/fonts, image layers shift with the viewport, selection is cleared, and any keyboard/IME/paste input returns to the live bottom.

## Skins and custom skins
The four built-ins (`macos-terminal`, `iterm2`, `kitty`, `powershell`) remain the base profiles and register first. Custom skins are declarative `*.toml` files under `$XDG_CONFIG_HOME/corvnox/skins` (or `$HOME/.config/corvnox/skins`), loaded at startup: top-level regular `*.toml` only (no recursion/symlinks), sorted, max 64 files of 64 KiB each. Invalid, duplicate, oversized or unreadable files are skipped with a warning and never panic; built-in names cannot be overridden (duplicates rejected).

[ui.tabs]
font_size = 13          # tab label font size in logical px (6..=64)
padding_x = 14          # logical px from tab strip left/right edges (0..=128)
padding_y = 5           # logical px from tab strip top/bottom edges (0..=64)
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
Kitty graphics (`\x1b_G...`, incl. `kitten icat`), Sixel (`\x1bP...q...\x1b\\`) and iTerm2 OSC 1337 `File=...` PNGs decode locally via `corvnox-graphics`, composite under text and stay quota-bounded; Kitty replies return to the PTY. The menu bar is actionable; the sidebar lists tabs, skin and modules; the status bar shows grid/panes/tabs/skin plus kernel metadata. Palette: type, arrows, enter, esc. Settings: up/down, left/right or +/- adjust, space toggle/cycle, enter apply+save, esc cancel. The event loop polls every ~8 ms while PTY/input activity is recent and falls back to the reload interval (500 ms) when idle; input/redraw events wake immediately. Background PTY output arriving while fully idle is noticed at the next idle wake (no fd-wait hook yet).

| Keys | Action |
|---|---|
| `Ctrl+Shift+T` / `W` | New / close tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab |
| `Ctrl+Shift+C` / `V` | Copy selection-or-screen / paste (protected) |
| `Ctrl+Shift+D` / `E` / `X` | Split vertical / horizontal / close pane |
| `Ctrl+Shift+]` / `[` | Focus next / previous pane |
| `Ctrl+Shift+=` / `-` / `0` | Zoom in / out / reset |
| `Ctrl+Shift+P` / `,` | Command palette / settings |
| `Ctrl+Alt+]` / `[` | Next / previous skin |
| `Ctrl+Alt+T/M/S/B/H` | Toggle tab/menu/status/sidebar/titlebar modules |
| `F11` / `Ctrl+Shift+Q` | Fullscreen / quit |

`WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke` prints `WINDOW_SMOKE_OK frames=2` (10 s). `window [--smoke] [--config <path>] [--help] [--version]`. `config: ...` = invalid TOML/range/color/enum/skin id; `graphics: request adapter` = no Vulkan/GLES adapter; `window: ...` = winit cannot reach Wayland/X11. AT-SPI remains pending; clipboard policy, paste protection, config persistence and kernel event wiring are implemented.
