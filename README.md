# window
Desktop GUI host for Corvnox Terminal. It owns the winit window/event loop, wgpu compositing/presentation, interchangeable UI skins/modules, window material resolution, post-processing effects and host keyboard/IME/focus routing; terminal state, PTY transport and input encoding stay in `session`, `platform`, `kernel` and `input`.
Linux is implemented: tabs (with `+` new-tab and per-tab close buttons), split panes with real layout and multi-view rendering (cached per-view textures/bind groups, dirty-pane uploads), modern anti-aliased RGBA chrome canvas with system sans UI font (`fonts` `system_ui`), rounded pills/cards/traffic lights, soft shadows, actionable menu headings with dropdowns, skin-driven titlebar/tabs (built-in macOS Terminal, iTerm2, kitty, PowerShell plus declarative custom skins loaded from disk), attachable/detachable titlebar/tab/actionable menu/status/sidebar modules, themed software renderer with local `fonts` engine (explicit path, family match, system discovery plus automatic Nerd Font/CJK Japanese-Chinese fallback) and bitmap fallback, `[ui.rendering]` toggles (`prefer_font`, `box_drawing`, `block_elements`, `braille`) feeding `corvnox-render` `RenderOptions`, local image protocols (iTerm2 OSC 1337, Sixel, Kitty via `corvnox-graphics` quotas + `corvnox-render` `ImageLayer`, Kitty replies routed back), mouse/wheel with scrollback viewport and customizable scrollbar, drag selection, clipboard copy/paste with paste protection, right-click context menu, optional copy-on-select and right-click paste, zoom, fullscreen, IME/focus, shortcuts, TOML config, `--config <path>`, command palette, settings modal with registry skin cycling and atomic persistence, theme presets/overrides, titlebar modes, opacity, parallel dirty-pane rendering without system glyphs, kernel `CoreEvent` handling, adaptive event-loop pacing and an accessibility tree model.
GPU path: `src/gpu/{presenter,compositor,material,scene,shaders}/` renders an offscreen premultiplied RGBA sRGB scene cleared with `background_opacity`, composites panes via `surface.rgba()` source-over, overlays chrome, optionally blurs the scene internally (separable glass) only under translucent chrome, runs active effect chains, then presents with global opacity and premultiplied alpha on Wayland (safe opaque fallback). Window materials resolve/apply through `corvnox-platform::window_material` with hints/fallback; Wayland blur is compositor-owned (Hyprland/KWin hints, GNOME/Sway/Wayland/X11 transparency only, `reduced_transparency=false` on Linux and no compositor rule edits), Windows uses the DWM backdrop adapter, and macOS vibrancy is pending with an honest solid fallback.
Effects: `src/effects/` implements a bounded kitty-compatible `.pipeline` subset (`textures a b persist`, `var`, `startgroup`/`endgroup`, `shaders`, animation directives, `attach`, `output_texture`), events `cursor-trail-move`, `bell`, `focus-in`, `focus-out`, `user:<name>`, external shader loading plus embedded `x-trail` (x-lightning port with `BOLT_*`/`SPARK_*` tunables), and WGSL `effect_main` over the `FxData`/`fx` prelude (`fx_backbuffer/fx_a/fx_b/fx_persist/fx_sampler`). Invalid pipelines/shaders are skipped with warnings; zero GPU cost when disabled or `shaders = []`; cursor trail state/events/deadline live in `src/app/state/effects.rs`.
Linux is the only native host implemented; macOS/Windows hosts remain skeletons (`src/hosts/{macos,windows}.rs`; packaging under `packaging/`). Pending: real macOS/Windows backends, native macOS vibrancy, real AT-SPI adapter, fd-based idle PTY wake, packaging wiring, startup bench and animated images. Wayland blur is applied by the compositor, not by `window`.
## Configuration
TOML at `$XDG_CONFIG_HOME/corvnox/window.conf` or `$HOME/.config/corvnox/window.conf`, or an explicit `--config <path>` (also used by the watcher). A missing file uses defaults; unknown keys and invalid values/colors/enums/skin ids fail startup. Live reload polls every ~500 ms, applies valid changes and keeps the last good config on errors. `[font]` tries an explicit TTF/OTF/TTC `path` first, then case-insensitive `family` match, then system discovery, falling back safely; `use_system = false` keeps the bitmap font. `[clipboard]` defaults all switches to `false`:
```toml
titlebar_mode = "custom" # native | custom | hidden
opacity = 0.9            # 0.2..=1.0 global multiplier
[font]
size = 12                # default 12 logical px
use_system = true
family = "JetBrains Mono"
path = "/usr/share/fonts/TTF/DejaVuSansMono.ttf"
[ui]
tab_bar_height = 36
skin = "kitty"
focus_ring = false
pane_border = 0
[ui.modules]
menu_bar = true
status_bar = true
sidebar = false
[ui.window]
background = "blur"      # solid | transparent | blur | acrylic | mica | vibrancy
opacity = 0.85           # 0.0..=1.0 background layer
blur = true              # internal glass when translucent
transparent_cells = false
[ui.window.transparency]
respect_reduced_transparency = true
fallback = "solid"       # solid | dim | none
# prefer = "acrylic"
[ui.rendering]
prefer_font = false      # true prefers font glyphs; sprites are fallback
box_drawing = true       # geometric sprites: U+2500..=257F
block_elements = true    # U+2580..=259F
braille = true           # U+2800..=28FF
[ui.tabs]
font_size = 13
padding_x = 14
padding_y = 5
show_new_button = true
show_close_button = true
[ui.scrollbar]
mode = "line"            # hidden | line | bar
line_width = 2
bar_width = 12
margin = 2
min_thumb = 24
[effects]
enabled = true
shaders = []             # ordered, max 16 names, 1..=64 chars
# shader_dir = "/path/to/shaders" # default XDG/HOME corvnox/shaders
allow_user_shaders = true
animation_step_ms = 8    # 1..=1000
[theme]
preset = "berlin"        # berlin | london | dracula | solarized-dark
[clipboard]
osc52_write = false
osc52_read = false
copy_on_select = false
right_click_paste = false
```
Settings-modal commits are persisted atomically (`window.conf` sibling temp file + rename, parent dirs created, validated TOML, 0600 on Unix). Write failures keep the last good file and log a warning; shortcut cycling (skin/module/titlebar) stays memory-only unless committed through settings.
## Clipboard, paste and kernel events
OSC 52 writes are denied by default; with `osc52_write = true` only selections `c`/`p` are accepted (strict base64 up to 1 MiB, valid UTF-8, control/bidi stripped). OSC 52 reads never return clipboard contents (no reply, or an explicit empty selection with `osc52_read = true`). Pastes are classified before the PTY regardless of bracketed paste: CR/LF, control characters or payloads over 256 KiB open a confirmation modal (`Enter`/`y` confirm, `Esc`/`n` cancel); single-line printable text pastes directly. Right click opens the themed context menu (Copy, Paste, Select screen) or pastes directly with `right_click_paste = true`; `copy_on_select = true` copies completed selections. `CoreEvent`s update bounded tab/pane metadata: sanitized titles, per-pane cwd, bell attention, notifications (status bar only), OSC 9;4 progress, OSC 133 shell mark/exit code and validated OSC 8 hyperlinks without auto-open.
## Custom skins
The four built-ins remain the base and register first. Custom skins are declarative top-level `*.toml` files under `$XDG_CONFIG_HOME/corvnox/skins` (or `$HOME/.config/corvnox/skins`), loaded at startup: sorted regular files only (no recursion/symlink following), max 64 files of 64 KiB each. Tables use `serde(default, deny_unknown_fields)`; style strings parse via `corvnox_skins` `FromStr`; `SkinDefinition::validate` rejects bad names, control characters, invalid text and geometry. Invalid, duplicate, oversized or unreadable files are skipped with warnings; unknown runtime skin names warn and fall back to `kitty`. Full schema and shortcuts: [Usage](docs/en/03-usage.md).
## Run
```sh
cd /home/x/github/corvnox/window
cargo run --release
./target/release/window --config /path/to/window.conf
WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window
WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke
# expected smoke output: WINDOW_SMOKE_OK frames=2
```
## Layout (RFMT)
- `src/app/` — event loop, app state, menu/titlebar/overlay routing, frame composition, config application, skin registry/cycling, graphics, kernel events, effects trail state, tab button input and a11y.
- `src/config/` — TOML loading/validation, `[ui.window]`/`[ui.rendering]`/`[ui.tabs]`/`[effects]`/`[clipboard]`, UI/font/theme/titlebar schema, polling reload, atomic persistence and bounded custom skin loader/name resolution.
- `src/clipboard/` — lazy system clipboard, OSC 52 strict base64/policy and paste risk classification.
- `src/gpu/` — present/offscreen compositor, view cache, internal glass blur, material policy/log, surface alpha mode and WGSL shaders.
- `src/effects/` — `.pipeline` parser/model, typed `var`, loader, WGSL prelude, runtime effect chain, scheduler and built-in `x-trail`.
- `src/fonts_bridge.rs` — local `fonts` engine adapter with bitmap fallback.
- `src/input/`, `src/panes/` — key/mouse mapping, shortcuts, actions; split layout/focus/zoom.
- `src/ui/` — chrome geometry, menus, titlebar, tab-strip geometry/hit-test, selection/highlight, theme, palette, settings, paste confirm, context menu, scrollbar, overlay and a11y.
- `src/session_bridge.rs`, `src/cli.rs`, `src/error.rs`, `src/hosts/` — PTY bridge, CLI (`--config`/`--smoke`), errors and hosts (Linux implemented; Windows/macOS skeletons, material dispatch via `platform`).
## Build, test and dependencies
```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```
`winit 0.30`, `wgpu 31`, `pollster`, `arboard`, `serde`, `toml`, and local staging crates `corvnox-session`, `corvnox-platform`, `corvnox-input`, `corvnox-render`, `corvnox-graphics`, `corvnox-skins`, `fonts`, `corvnox-kernel`, `corvnox-types`. Unit tests cover config (including `[ui.window]`, `[ui.rendering]`, `[ui.tabs]`, `[effects]`), UI chrome/menu/titlebar/tab-button geometry, app state (cursor trail, tab-button clicks), GPU/compositor/material helpers, effects pipeline/loader/scheduler/runtime, graphics and clipboard/OSC 52 policy; `--smoke` exercises window + GPU compositor/presenter + PTY + renderer end to end.
## Documentation and license
Bilingual docs: [`docs/README.md`](docs/README.md), [English](docs/en/00-index.md), [Español](docs/es/00-index.md). Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0 unless stated otherwise; code snippets inherit GPL-3.0-or-later.

## History search
**Find...** in the right-click menu, `Ctrl+Shift+F` or **Find History** in the
command palette opens local literal search in the active pane. Type a query
and press Enter to find the newest result; Enter/Up, Shift+F3 or Prev moves
older, Shift+Enter/Down, F3 or Next moves newer. Scroll the active viewport
with the mouse wheel; visible stored matches are highlighted, with the
current match drawn in the configured selection colors. Escape or Close closes
the panel; Ctrl+U clears the query. Case is sensitive by default. **Case**
(Alt+C) toggles Unicode lowercase comparison; **Word** (Alt+W) requires
non-word boundaries (letters, numbers and underscores form words, including
combining marks in their terminal grapheme). This is not full Unicode case
folding, normalization or language-specific word segmentation. Options
re-run a nonempty query; typing still waits for Enter to avoid scanning large
histories on every keypress. The search joins soft wraps, respects hard line
breaks, highlights wide glyphs, and excludes the alternate screen. Queries are
bounded to 256 UTF-8 bytes and the latest 2048 matches are navigable and
highlightable (`*` indicates older matches were omitted).
Output or resizing invalidates coordinates; press Enter to refresh. Search
input never goes to the PTY. Closing leaves the viewport at the last result.

## Optional terminal palettes
Named ANSI overrides under `[theme.palette]` support all 16 standard
colors (e.g. `blue = "#8AA9FF"`, `bright_blue = "#B3C5FF"`). Unspecified
entries retain kernel defaults. The initial foreground, background, cursor
and ANSI colors are passed to the existing session API for each new tab,
split or window. Live reload updates renderer/chrome tokens immediately;
existing PTYs retain their initial ANSI palette. Restart or open a new pane
to see new ANSI defaults. To try the optional Dex_CS profile without
overwriting your configuration:

```sh
cargo run --release -- --config examples/dex-cs.conf
```
