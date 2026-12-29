# window
Desktop GUI host for Corvnox Terminal. It owns the winit window/event loop, wgpu presentation, interchangeable UI skins/modules and host keyboard/IME/focus routing; terminal state, PTY transport and input encoding stay in `session`, `platform`, `kernel` and `input`.
Linux is implemented: tabs, split panes with real layout and wgpu multi-view rendering (cached per-view textures/bind groups, dirty-pane uploads), modern anti-aliased RGBA chrome canvas with system sans UI font (`fonts` `system_ui`), rounded pills/cards/traffic lights, soft shadows, actionable menu headings with dropdowns, skin-driven titlebar/tabs (built-in macOS Terminal, iTerm2, kitty, PowerShell plus declarative custom skins loaded from disk), attachable/detachable titlebar/tab/actionable menu/status/sidebar modules, themed software renderer with local `fonts` engine (explicit path, family match, system discovery plus automatic Nerd Font/CJK Japanese-Chinese fallback) and bitmap fallback, local image protocols (iTerm2 OSC 1337, Sixel, Kitty via `corvnox-graphics` quotas + `corvnox-render` `ImageLayer`, Kitty replies routed back), mouse/wheel with scrollback viewport and customizable scrollbar (default minimal 2 px `line` (thumb only, no visible track; optional `hidden` for wheel/touchpad-only scrolling or `bar`), theme-derived colors; wheel/track scroll history when the app is not in mouse mode; typing/input returns to the live bottom; scrollback rows render with glyphs/theme and images shift with the viewport), drag selection, clipboard copy/paste with paste protection, right-click context menu (Copy/Paste/Select screen), optional copy-on-select and right-click paste, zoom, fullscreen, IME/focus, shortcuts, TOML config, `--config <path>`, command palette (`Ctrl+Shift+P`), settings modal (`Ctrl+Shift+,`) with registry skin cycling and atomic persistence, theme presets/overrides, titlebar modes (`native`/`custom`/`hidden`), best-effort opacity, parallel dirty-pane rendering without system glyphs, kernel `CoreEvent` handling (title/cwd/bell/OSC 52/notification/progress/shell marks/hyperlinks), adaptive event-loop pacing and an accessibility tree model. macOS/Windows hosts remain skeletons (`src/hosts/{macos,windows}.rs`; packaging under `packaging/`). Pending: real AT-SPI adapter, restart-dependent transparency/decorations, animated images, fd-based idle PTY wake, macOS/Windows backends, packaging wiring and startup bench.

## Configuration
TOML at `$XDG_CONFIG_HOME/corvnox/window.conf` or `$HOME/.config/corvnox/window.conf`, or an explicit `--config <path>` (also used by the watcher). A missing file uses defaults; unknown keys and invalid values/colors/enums/skin ids fail startup. Live reload polls every ~500 ms, applies valid changes and keeps the last good config on errors. `[font]` tries an explicit TTF/OTF/TTC `path` first, then case-insensitive `family` match, then system discovery, falling back safely; `use_system = false` keeps the bitmap font. `[clipboard]` defaults all switches to `false`:
```toml
padding = 10             # terminal content padding inside the pane (default 10)
[font]
size = 12                # default 12 logical px
use_system = true
family = "JetBrains Mono"  # optional family/filename match
path = "/usr/share/fonts/TTF/DejaVuSansMono.ttf" # TTF/OTF/TTC, wins
[ui]
tab_bar_height = 36       # logical px; leaves vertical room for labels and active line
skin = "kitty"           # built-in id or custom skins/<id>.toml
focus_ring = false       # true enables the blue active-pane focus ring (off by default)
pane_border = 0          # 0 = no pane outline (default); 1+ draws neutral borders
[ui.modules]             # omitted entries inherit the skin defaults
menu_bar = true
status_bar = true
sidebar = false
# tab_indicator = "dot"  # optional override: none | top | bottom/line | dot
[ui.scrollbar]
mode = "line"           # hidden (wheel/touchpad only) | line (default) | bar
line_width = 2          # logical px for line mode (1..=16)
bar_width = 12          # logical px for bar mode (3..=64)
margin = 2              # logical px from pane edge (0..=64)
min_thumb = 24          # logical px minimum thumb (4..=256)
[ui.tabs]
font_size = 13          # tab label font size in logical px (6..=64)
padding_x = 14          # logical px between tabs and strip side edges (0..=128)
padding_y = 5           # logical px between tabs and strip top/bottom edges (0..=64)
[theme]
preset = "berlin"        # berlin default dark | london light | dracula | solarized-dark
[clipboard]
osc52_write = false      # opt in to bounded OSC 52 writes for selections c/p
osc52_read = false       # opt in to empty OSC 52 read replies; never sends contents
copy_on_select = false   # copy a finished drag selection automatically
right_click_paste = false # right click pastes directly (still paste-protected)
```
Settings-modal commits are persisted atomically (`window.conf` sibling temp file + rename, parent dirs created, validated TOML, 0600 on Unix). Write failures keep the last good file and log a warning; shortcut cycling (skin/module/titlebar) stays memory-only unless committed through settings.

## Clipboard, paste and kernel events
OSC 52 writes are denied by default; with `osc52_write = true` only selections `c`/`p` are accepted, base64 is strictly decoded up to 1 MiB, invalid UTF-8 is rejected, and control/bidi characters are stripped before writing. OSC 52 reads never return clipboard contents: default no reply; `osc52_read = true` replies with an explicit empty selection. Pastes are classified before reaching the PTY regardless of bracketed paste: CR/LF, control characters or payloads over 256 KiB open a confirmation modal (`Enter`/`y` confirm, `Esc`/`n` cancel); single-line printable text pastes directly. Right click opens the themed context menu (Copy, Paste, Select screen); with `right_click_paste = true` it pastes directly, and both paths still honor paste protection and terminal mouse reporting. `copy_on_select = true` copies completed mouse selections. `CoreEvent`s update bounded tab/pane metadata: sanitized titles, per-pane cwd, bell attention (`request_user_attention`), notifications (status bar only, never system chrome), OSC 9;4 progress (state `0` clears), OSC 133 shell mark/exit code and validated OSC 8 hyperlinks stored without auto-open accessors.

## Custom skins
The four built-ins remain the base and register first. Custom skins are declarative top-level `*.toml` files under `$XDG_CONFIG_HOME/corvnox/skins` (or `$HOME/.config/corvnox/skins`), loaded at startup: sorted regular files only (no recursion/symlink following), max 64 files of 64 KiB each. Tables use `serde(default, deny_unknown_fields)` so omitted fields inherit kitty; style strings parse via `corvnox_skins` `FromStr`; `SkinDefinition::validate` rejects bad names, control characters, invalid text and geometry. Invalid, duplicate (including built-in names), oversized or unreadable files are skipped with warnings and never panic. Unknown runtime skin names warn and fall back to `kitty`; cycling (shortcuts, menus, settings, palette) walks built-ins then custom skins.
```toml
name = "aurora"          # required [a-z0-9_-], 1..=64, alnum ends
label = "Aurora"         # optional; omitted keys inherit kitty defaults
menu_labels = ["File", "Edit", "Help"] # unknown headings skipped
[titlebar]
height = 36
[titlebar.controls]
side = "left"            # left | right
style = "glyphs"         # traffic-lights | glyphs | dots
[tabs]
style = "kitty-compact"  # mac-rounded | iterm-flat | kitty-compact | windows-slanted
accent = "bottom"        # none | top | bottom/line | dot
```
Full schema, validation bounds, shortcuts and troubleshooting: [Usage](docs/en/03-usage.md). Built-in profiles/registry API: `skins/` crate.

## Run
```sh
cd /home/x/github/corvnox/window
cargo run --release
./target/release/window --config /path/to/window.conf
cargo build --release && ./target/release/window
WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window
WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke
# expected smoke output: WINDOW_SMOKE_OK frames=2
```

## Layout (RFMT)
- `src/app/` — event loop, app state, menu/titlebar/overlay routing, frame composition, config application, skin registry/cycling, graphics, kernel events and a11y.
- `src/config/` — TOML loading/validation, `[clipboard]`, UI/font/theme/titlebar schema, polling reload, atomic persistence and `skin/` bounded custom loader/name resolution.
- `src/clipboard/` — lazy system clipboard, OSC 52 strict base64/policy (`osc52.rs`) and paste risk classification (`paste.rs`).
- `src/gpu/` — wgpu surface, multi-view blit pipeline, cached view textures, dirty uploads and alpha/opacity selection.
- `src/fonts_bridge.rs` — local `fonts` engine adapter with bitmap fallback.
- `src/input/` — key/mouse mapping, shortcuts, overlay keys and actions.
- `src/panes/` — split layout tree, focus order and zoom rectangles.
- `src/ui/` — chrome geometry (resolved `SkinDefinition`), menus, titlebar, tabs, selection/highlight, theme, palette, settings, paste confirm, context menu, scrollbar, overlay and a11y model.
- `src/session_bridge.rs`, `src/cli.rs`, `src/error.rs`, `src/hosts/` — PTY bridge, options (`--config`)/errors and hosts.

## Build, test and dependencies
```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test   # 198 unit tests
```
`winit 0.30`, `wgpu 31`, `pollster`, `arboard`, `serde`, `toml`, and local staging crates `corvnox-session`, `corvnox-platform`, `corvnox-input`, `corvnox-render`, `corvnox-graphics`, `corvnox-skins`, `fonts`, `corvnox-kernel`, `corvnox-types`.

## Documentation and license
Bilingual docs: [`docs/README.md`](docs/README.md), [English](docs/en/00-index.md), [Español](docs/es/00-index.md). Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0 unless stated otherwise; code snippets inherit GPL-3.0-or-later.

## History search
**Find...** in the right-click menu, `Ctrl+Shift+F` or **Find History** in the
command palette opens local
case-sensitive search in the active pane. Type a query and press Enter to
find the newest result; Enter/Up or Prev moves older, Shift+Enter/Down or
Next moves newer. Escape or Close closes the panel. The search joins soft
wraps, respects hard line breaks, highlights wide glyphs, and excludes the
alternate screen. Queries are bounded to 256 UTF-8 bytes and the latest
2048 matches are navigable (`*` indicates older matches were omitted).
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
