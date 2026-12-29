# window — usage
English | [Español](../es/03-usage.md)
## Run
From the repository: `cd /home/x/github/corvnox/window && cargo run --release`. Build once: `cargo build --release && ./target/release/window`. Pass `--config <path>` (or `--config=<path>`) to load and watch a specific TOML file; otherwise `$XDG_CONFIG_HOME/corvnox/window.conf` or `$HOME/.config/corvnox/window.conf` is used. Wayland: `WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window`. `window` spawns `$SHELL` (fallback `/bin/sh`) with `initial_cols`/`initial_rows` (default 120x36 cells at 8x16 px plus padding). DPI scales cell metrics, padding and chrome; resize updates each pane grid.
## Configuration
TOML at the default path or `--config <path>`. Missing files use defaults; unknown keys, invalid values/colors/enums/skin ids fail startup with `config: ...`. Live reload polls every ~500 ms and keeps the last good config on errors. Top-level keys: `cell_width`/`cell_height` 1..=256, `padding` 0..=1024 (default 10), `initial_cols` 1..=4096, `initial_rows` 1..=2048, `title`, `scrollback_lines` 0..=1_000_000, `opacity` 0.2..=1.0 (global multiplier, default 1.0), `titlebar_mode` (`native` | `custom` | `hidden`). `[ui]` accepts `tab_bar_height` 0..=512 (default 36), `pane_gap` 0..=128, `pane_border`/`focus_border` 0..=64, `focus_ring` (default false), `tab_indicator`, `tab_width` 1..=4096, `skin`. `[ui.window]` (`background = solid|transparent|blur|acrylic|mica|vibrancy` default `solid`; `opacity` 0.0..=1.0 background layer default 1.0; `blur` default false; `transparent_cells` default false), `[ui.window.transparency]` (`respect_reduced_transparency` default true; `fallback = solid|dim|none` default `solid`; optional `prefer` background), `[ui.rendering]` (`prefer_font` default false prefers font glyphs; `box_drawing`, `block_elements`, `braille` default true control geometric sprites for U+2500..=257F / U+2580..=259F / U+2800..=28FF), `[ui.tabs]` (`enabled` default true; `font_size` 6..=64, `padding_x` 0..=128, `padding_y` 0..=64, `show_new_button`/`show_close_button` default true; optional `#rrggbb` colors `strip_bg`, `active_bg`, `active_fg`, `inactive_bg`, `inactive_fg`, `accent`; ordered `[[ui.tabs.color_rules]]` match `match_title`/`match_cwd` wildcards with those colors, later rules/manual override win), `[ui.scrollbar]` (`mode = hidden|line|bar`, widths/margin/min thumb as before).
```toml
titlebar_mode = "custom" # native | custom | hidden
opacity = 0.9            # 0.2..=1.0 global multiplier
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
[ui.window]
background = "blur"      # solid | transparent | blur | acrylic | mica | vibrancy
opacity = 0.85           # 0.0..=1.0 background layer
blur = true              # default false; enables internal glass when translucent
transparent_cells = false
[ui.window.transparency]
respect_reduced_transparency = true
fallback = "solid"       # solid | dim | none
# prefer = "acrylic"     # optional override of background
[ui.rendering]
prefer_font = false      # true prefers font glyphs; sprites are fallback
box_drawing = true       # geometric sprites for U+2500..=257F
block_elements = true    # U+2580..=259F
braille = true           # U+2800..=28FF
[ui.tabs]
enabled = true           # false hides the tab strip and its buttons
font_size = 13           # 6..=64; padding_x = 14, padding_y = 5 (prose above)
show_new_button = true   # show_close_button = true below
show_close_button = true
# optional colors: strip_bg/active_bg/active_fg/inactive_bg/inactive_fg/accent; [[ui.tabs.color_rules]] match_title/match_cwd per-tab
[ui.scrollbar]
mode = "line"            # hidden | line (default) | bar
line_width = 2           # 1..=16; bar_width = 12 (3..=64)
margin = 2               # 0..=64; min_thumb = 24 (4..=256)
[effects]
enabled = true           # default true; false/empty shaders = zero GPU work
shaders = []             # default []; ordered, max 16, 1..=64 chars [A-Za-z0-9._-]
# shader_dir = "/path/to/shaders" # default XDG/HOME corvnox/shaders
allow_user_shaders = true # default true; regular files only
animation_step_ms = 8    # default 8, range 1..=1000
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
Font selection prefers `[font].path` (TTF/OTF/TTC), then `[font].family` (case-insensitive match), then system discovery; unset/unmatched/unloadable values fall back to discovery. Theme tokens: `background`, `foreground`, `cursor`, `ui_background`, `ui_foreground`, `border`, `focus`, `selection_bg`, `selection_fg` (`#rrggbb`). Committing settings (`Enter`) writes validated TOML atomically (sibling temp + rename, parent dirs, 0600 on Unix) to the active path; failures keep the last good file and no write happens without a path. Cycling shortcuts stay memory-only unless committed.
## Glass, window materials and effects
`[ui.window]` maps to `corvnox_platform::window_material` and resolves `prefer` -> background/`blur` -> reduced transparency -> capability -> fallback. Wayland blur is compositor-owned (Hyprland/KWin get a diagnostic hint; GNOME/Sway/Wayland/X11 only support transparency; `reduced_transparency` is always false on Linux and compositor rules are never edited). Windows uses DWM backdrops; macOS vibrancy is pending and honestly falls back to solid. Background `opacity` clears the scene; top-level `opacity` multiplies in the present pass; opaque surfaces and reduced solid fallbacks force both to 1.0. Internal glass (`blur` or a blur-capable material) is a separable wgpu blur applied only under translucent chrome when the surface supports alpha.
`[effects]` loads external or built-in pipelines only when `enabled` and `shaders` are non-empty. Format is a bounded kitty-compatible subset: `textures a b persist`, `var <type> <name> <value>`, `startgroup`/`endgroup`, `shaders <name>...`, `animation_start/stop/step/curve/toggle/duration/reverse/loops`, `attach`, `output_texture default|a|b|persist`. Events are `cursor-trail-move`, `bell`, `focus-in`, `focus-out`, `user:<name>`. User pipelines resolve as folder bundles `<dir>/<name>/<name>.pipeline` (shaders inside the folder), legacy flat `<dir>/<name>.pipeline`, or absolute path only with `allow_user_shaders = true`, from `shader_dir` or `$XDG_CONFIG_HOME/corvnox/shaders` / `$HOME/.config/corvnox/shaders`; regular files only, max 64 pipelines and 256 KiB per file; invalid pipelines/shaders are skipped with warnings. Built-in `x-trail` ports x-lightning with `BOLT_*`/`SPARK_*` tunables.
```text
# ~/.config/corvnox/shaders/crt/crt.pipeline (shader: crt/crt.wgsl)
textures a b persist
var float FLICKER 0.05
startgroup
    shaders crt
    var float SCAN 0.2
    animation_start cursor-trail-move|bell
    animation_stop 720
    animation_step 8
    animation_curve ease-out
    animation_reverse no
    animation_loops 0
    output_texture default
endgroup
```
A shader is WGSL defining `fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32>`; the prelude supplies `FxData`/`fx`, `fx_backbuffer`, `fx_a`, `fx_b`, `fx_persist`, `fx_sampler` and sampling helpers. Pipeline `var` values replace matching typed `const NAME: <type> = ...;` declarations (group scope wins). Each group has at most 8 shaders, 16 groups, 64 vars per scope and 256 total; timing values are milliseconds (duration up to 24 h).
## Tabs, clipboard, shortcuts and smoke
`[ui.tabs].show_new_button` adds a skin-styled `+` button at the right of the strip (tabs never overlap it); `show_close_button` shows a themed close icon per tab when the skin allows it and the slot is wide enough. Clicking `+` creates a tab, a close icon closes that tab (closing the last exits), and a slot activates it; the strip consumes these clicks so terminal mouse reporting never sees them.
OSC 52 writes are denied by default; opt-in accepts only `c`/`p`, strict base64 ≤1 MiB, valid UTF-8, strips controls/bidi. Reads never leak clipboard text (no reply or an explicitly empty selection). Pastes are checked before the PTY regardless of bracketed paste: CR/LF, control characters or >256 KiB open the protection modal (`Enter`/`y` confirms, `Esc`/`n` cancels); single-line printable text pastes directly. Right click opens Copy/Paste/Select screen (`right_click_paste = true` pastes directly, still protected); `copy_on_select` copies finished drags. Kernel `CoreEvent`s update bounded state: sanitized titles, per-pane cwd, bell attention, status-bar notifications, OSC 9;4 progress, OSC 133 shell marks and validated OSC 8 hyperlinks without auto-open. The status bar/a11y expose cwd, progress, bell, notes and exit codes without layout changes.

| Keys | Action |
|---|---|
| `Ctrl+Shift+T` / `W` | New / close tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab |
| `Ctrl+Shift+C` / `V` | Copy selection-or-screen / paste (protected) |
| `Ctrl+Shift+D` / `E` / `X` | Split vertical / horizontal / close pane |
| `Ctrl+Shift+]` / `[` / `=` / `-` / `0` | Focus / zoom in / out / reset |
| `Ctrl+Shift+P` / `,` | Command palette / settings |
| `Ctrl+Alt+]` / `[` | Next / previous skin |
| `Ctrl+Alt+T/M/S/B/H` | Toggle tab/menu/status/sidebar/titlebar modules |
| `F11` / `Ctrl+Shift+Q` | Fullscreen / quit |

`WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke` prints `WINDOW_SMOKE_OK frames=2` (10 s). `window [--smoke] [--config <path>] [--help] [--version]`. `config: ...` = invalid TOML/range/color/enum/skin id; `graphics: request adapter` = no Vulkan/GLES adapter; `window: ...` = winit cannot reach Wayland/X11. AT-SPI remains pending; blur on Wayland is applied by the compositor; macOS/Windows native backends are pending.
