# window — usage
English | [Español](../es/03-usage.md)
## Run
From the repository: `cargo run --release` (from the repository root). Build once: `cargo build --release && ./target/release/window`. Pass `--config <path>` (or `--config=<path>`) to load and watch a specific TOML; otherwise `$XDG_CONFIG_HOME/corvnox/window.conf` or `$HOME/.config/corvnox/window.conf` is used. `window` spawns `$SHELL` (fallback `/bin/sh`) with `initial_cols`/`initial_rows` (default 120x36 cells at 8x16 px plus padding). DPI scales cell metrics, padding and chrome; resize updates each pane grid. `--detached-tab` opens a detached tab window (used by tab tear-off).
## Configuration
TOML at the default path or `--config <path>`. Missing files use defaults; unknown keys, invalid values/colors/enums/skin ids fail startup with `config: ...`. Live reload polls every ~500 ms and keeps the last good config on errors. Core keys: `cell_width`/`cell_height` 1..=256, `padding` 0..=1024 (10), `initial_cols` 1..=4096, `initial_rows` 1..=2048, `title`, `scrollback_lines` 0..=1_000_000, `opacity` 0.2..=1.0, `titlebar_mode` (`native`|`custom`|`hidden`). `[ui]` accepts `tab_bar_height` 0..=512, `pane_gap` 0..=128, `pane_border`/`focus_border` 0..=64, `focus_ring`, `tab_indicator`, `tab_width` 1..=4096, `skin`. `[ui.window]` (`background = solid|transparent|blur|acrylic|mica|vibrancy`, `opacity` 0.0..=1.0, `blur`, `transparent_cells`), `[ui.window.transparency]` (`respect_reduced_transparency`, `fallback = solid|dim|none`, `prefer`), `[ui.rendering]` (`prefer_font`, `box_drawing`, `block_elements`, `braille`), `[ui.tabs]` (`enabled`, `font_size` 6..=64, `padding_x` 0..=128, `padding_y` 0..=64, `show_new_button`, `show_close_button`, optional `#rrggbb` colors and ordered `[[ui.tabs.color_rules]]` matching `match_title`/`match_cwd`; manual override wins), `[ui.scrollbar]` (`mode = hidden|line|bar`, widths/margin/min thumb).
```toml
titlebar_mode = "custom" # native | custom | hidden
opacity = 0.9            # 0.2..=1.0
[font]
size = 12                # 6..=128
use_system = true        # false keeps bitmap font
family = "JetBrains Mono"
path = "/usr/share/fonts/TTF/DejaVuSansMono.ttf"
[theme]
preset = "berlin"        # berlin | london | dracula | solarized-dark
[clipboard]
osc52_write = false      # opt-in bounded OSC 52 writes (c/p, 1 MiB)
osc52_read = false       # opt-in empty read replies; never leaks clipboard
copy_on_select = false
right_click_paste = false # direct paste still protected
[effects]
enabled = true
shaders = []             # ordered, max 16 names, 1..=64 chars
allow_user_shaders = true
animation_step_ms = 8    # 1..=1000
```
## Fase 1 feature configuration
All new tables use `serde(default, deny_unknown_fields)`, are range-validated and default to current behavior: `[blocks]` (`enabled=true`, `max_blocks=256`), `[shell_integration]` (`enabled=true`, `install_shell=true`, `install_terminfo=true`, optional `shell_dir`/`terminfo_dir`; copies embedded session assets, never executes them), `[search]` (`default_case_sensitive=true`, `default_whole_word=false`, `max_matches=2048`), `[copy_mode]` (`enabled=true`, `page_lines=10`), `[links]` (`enabled=true`, `require_confirmation=true`, `hover_underline=true`, `allowed_schemes=["http","https","mailto"]` max 8), `[notifications]` (`enabled=true`, `center_enabled=true`, `quiet_bells=true`, `max_items=64`), `[restore]` (`enabled=false`, `save_on_change=false`, `restore_cwd=true`, `max_tabs=16`, `max_panes_per_tab=16`; XDG state file mode 0600, metadata only, no clipboard/secrets), `[panes]` (`keyboard_step=0.05`, `divider_hit_px=4`, `max_saved_layouts=16`, `max_panes_per_tab=16`, `per_pane_zoom=true`), `[tabs]` (`rename_enabled=true`, `max_title_chars=64`, `pin_blocks_close=true`, `pin_keep_first=true`, `overflow_scroll=true`, `quick_selector_max=12`, `manual_color_enabled=true`, `allow_detach=true`, `detach_spawn=true`), `[profiles]` (`enabled=true`, `directory` default XDG `corvnox/profiles`, `max_profiles=32`, `max_file_bytes=16384`, embedded `[[profiles.entries]]` with `name`, `shell`, `cwd`, `env_allowlist`, `theme`; secret-like env names rejected), `[a11y]` (`enabled=true`, `atspi_bridge=false`, `include_ime=true`, `max_nodes=512`), `[motion]` (`respect_reduced_motion=true`, `reduced=false`, `scale_percent=100`), `[cursor]` (`shape = block|bar|underline`, `blink=true`, `style = compress|blink|steady|expand` default `compress`, `blink_period_ms = 1000` in `200..=5000`), `[quake]` (`enabled=false`, `width_percent=80`, `height_percent=40`, `top=true`, `focus_on_show=true`), `[broadcast]` (`enabled=false`, `max_panes=8`), `[export]` (`enabled=true`, `max_bytes=262144`, optional `path`), `[ssh_panel]` (`enabled=false`, `helper="corvnox-ssh"`, `allow_network=false`, `allow_spawn=false`, `timeout_ms=1500`, `max_profiles=32`, `max_output_bytes=65536`; helper detected on PATH, `list`/`show` bounded subprocess, connect requires both capabilities and confirmation, no passwords/keys stored, hidden when absent), `[plugins]` (`enabled=false`, `max_surfaces=8`, `max_widgets=16`, `surfaces=[]` allowed `status|sidebar|overlay`; declarative only, no native ABI), `[shortcuts]` (`enabled=true`, `[[shortcuts.bindings]]` with valid action name and chord like `Ctrl+Shift+Y`, max 32), `[gallery]` (`enabled=true`, `live_preview=true`, `max_skins=64`).
## Glass, window materials and effects
`[ui.window]` maps to `corvnox_platform::window_material` and resolves `prefer` -> background/`blur` -> reduced transparency -> capability -> fallback. Wayland blur is compositor-owned (Hyprland/KWin get a diagnostic hint; GNOME/Sway/Wayland/X11 only support transparency; `reduced_transparency` is always false on Linux and compositor rules are never edited). Windows uses DWM backdrops; macOS vibrancy is pending and falls back to solid. Background `opacity` clears the scene; top-level `opacity` multiplies in the present pass; opaque surfaces and reduced solid fallbacks force both to 1.0. Internal glass (`blur` or a blur-capable material) is a separable wgpu blur applied only under translucent chrome when the surface supports alpha. Reduced-motion (`[motion]`) sets the animation scale to zero when reduced is requested and respected.
`[effects]` loads external or built-in pipelines only when `enabled` and `shaders` are non-empty. Format: `textures a b persist`, `var <type> <name> <value>`, `startgroup`/`endgroup`, `shaders <name>...`, `animation_start/stop/step/curve/toggle/duration/reverse/loops`, `attach`, `output_texture default|a|b|persist`. Events: `cursor-trail-move`, `bell`, `focus-in`, `focus-out`, `user:<name>`. User pipelines resolve as `<dir>/<name>/<name>.pipeline`, flat `<dir>/<name>.pipeline`, or absolute path only with `allow_user_shaders = true`, from `shader_dir` or XDG `corvnox/shaders`; regular files only, max 64 pipelines and 256 KiB each; invalid entries skipped with warnings. Built-in `x-trail` ports x-lightning with `BOLT_*`/`SPARK_*` tunables.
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
A shader is WGSL defining `fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32>`; the prelude supplies `FxData`/`fx`, backbuffer, persistent textures, sampler and helpers. Pipeline `var` values replace matching typed `const NAME: <type> = ...;` declarations (group scope wins). Each group has at most 8 shaders, 16 groups, 64 vars per scope and 256 total; timings are milliseconds.
## Daily features, tabs, links, accessibility and smoke
Command blocks are bounded per-pane histories built from OSC 133 `A/B/C/D` marks (sanitized command/output text and exit status); palette actions navigate prev/next, copy command/output and jump to prompt. Tabs support sanitized manual rename (`F2` or palette), pin/unpin (`F4`; pinned tabs block close and stay first when configured), reorder left/right (`Ctrl+Shift+PageUp/PageDown`), detach to `--detached-tab` window, overflow/quick selector (`F5`) and manual color cycle that wins over color rules. Pane split dividers are draggable with the mouse and resizable by keyboard actions; saved layouts are named/bounded and per-pane zoom toggles independently (`F6`). Restore saves bounded tab/pane layout, cwd and title metadata atomically (`0600`, XDG state) and restores on startup when `[restore].enabled`; corrupt/unsafe state is ignored. Links show hover state, never auto-open, require a confirmation modal showing the sanitized URI under the scheme allowlist, and appear in the context menu. Search next/previous (`F3`/`Shift+F3` or palette) and command-block jump use configured filters/limit. Copy mode (`F7`) moves by char/line/page, extends with Space, copies with Enter/Ctrl+C and exits with Esc/q. Dropped file paths are quoted/sanitized and confirmed before pasting; notifications/bells collect in a bounded bell center (`F9` or palette). Profiles can open tabs with allowlisted env/cwd/theme; scrollback export writes bounded sanitized text. Quick terminal/dropdown (`[quake]`), opt-in broadcast input (`[broadcast]`), configurable shortcuts, gallery theme/skin live preview/apply, optional SSH helper panel and declarative plugin surfaces are wired. Accessibility exposes tabs, panes, focus, new controls, IME status and notifications; `[a11y].atspi_bridge` maps the deterministic tree to a dependency-free AT-SPI adapter seam (a real D-Bus adapter requires an optional out-of-process dependency; default build stays dependency-free). Shell integration install copies embedded `corvnox-session` shell/terminfo assets after confirmation.
OSC 52 writes are denied by default; opt-in accepts only `c`/`p`, strict base64 ≤1 MiB, valid UTF-8, strips controls/bidi. Reads never leak clipboard text (no reply or explicitly empty selection). Pastes are checked before the PTY regardless of bracketed paste: CR/LF, controls or >256 KiB open the protection modal (`Enter`/`y` confirm, `Esc`/`n` cancel); single-line printable text pastes directly. Right click opens the themed menu (Copy, Paste, Select screen, Find..., plus Open/Copy link when hovering a link) or pastes directly with `right_click_paste = true` (still protected); `copy_on_select` copies finished drags. Kernel `CoreEvent`s update bounded state: sanitized titles, per-pane cwd, bell attention, notifications, OSC 9;4 progress, OSC 133 marks/blocks and validated OSC 8 hyperlinks without auto-open. The status bar/a11y expose cwd, progress, bell, notes, exit codes and feature state.

| Keys | Action |
|---|---|
| `Ctrl+Shift+T` / `W` | New / close tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab |
| `Ctrl+Shift+C` / `V` | Copy selection-or-screen / paste (protected) |
| `Ctrl+Shift+D` / `E` / `X` | Split vertical / horizontal / close pane |
| `Ctrl+Shift+]` / `[` / `=` / `-` / `0` | Focus / zoom in / out / reset |
| `Ctrl+Shift+P` / `,` | Command palette / settings |
| `F2` / `F3` / `F4` / `F5` / `F6` / `F7` / `F8` / `F9` | Rename / Search next / Pin / Quick tabs / Pane zoom / Copy mode / Quick terminal / Notifications |
| `Ctrl+Shift+R` / `Z` / `B` / `L` / `O` | Rename / Pane zoom / Broadcast / Quick tabs / Open link |
| `Ctrl+Alt+]` / `[` / `Q` / `N` / `R` | Skins / quick terminal / notifications / export |
| `Ctrl+Alt+T/M/S/B/H` | Toggle tab/menu/status/sidebar/titlebar modules |
| `F11` / `Ctrl+Shift+Q` | Fullscreen / quit |

`WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke` prints `WINDOW_SMOKE_OK frames=2` (10 s). `window [--smoke] [--detached-tab] [--config <path>] [--help] [--version]`. `config: ...` = invalid TOML/range/color/enum/skin id/action/chord; `graphics: request adapter` = no Vulkan/GLES adapter; `window: ...` = winit cannot reach Wayland/X11. Blur on Wayland is applied by the compositor; macOS/Windows native backends are pending.
