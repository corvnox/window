# window
Desktop GUI host for Corvnox Terminal. It owns the winit window/event loop, wgpu presentation, interchangeable UI skins/modules and host keyboard/IME/focus routing; terminal state, PTY transport and input encoding stay in `session`, `platform`, `kernel` and `input`.
Linux is implemented: tabs, split panes with real layout and wgpu multi-view rendering (cached per-view textures/bind groups, dirty-pane uploads), modern anti-aliased RGBA chrome canvas with system sans UI font (`fonts` `system_ui`), rounded pills/cards/traffic lights, soft shadows, actionable menu headings with dropdowns, skin-driven titlebar/tabs (built-in macOS Terminal, iTerm2, kitty, PowerShell plus declarative custom skins loaded from disk), attachable/detachable titlebar/tab/actionable menu/status/sidebar modules, themed software renderer with local `fonts` engine (explicit path, family match, system discovery) and bitmap fallback, local image protocols (iTerm2 OSC 1337, Sixel, Kitty via `corvnox-graphics` quotas + `corvnox-render` `ImageLayer`, Kitty replies routed back), mouse/wheel, drag selection, clipboard copy/paste, zoom, fullscreen, IME/focus, shortcuts, TOML config, command palette (`Ctrl+Shift+P`), settings modal (`Ctrl+Shift+,`) with registry skin cycling, theme presets/overrides, titlebar modes (`native`/`custom`/`hidden`), best-effort opacity, parallel dirty-pane rendering without system glyphs, and an accessibility tree model. macOS/Windows hosts remain skeletons (`src/hosts/{macos,windows}.rs`; packaging under `packaging/`). Pending: real AT-SPI adapter, settings persistence to `window.conf`, restart-dependent transparency/decorations, animated images, macOS/Windows backends, packaging wiring and startup bench.

## Configuration
TOML at `$XDG_CONFIG_HOME/corvnox/window.conf` or `$HOME/.config/corvnox/window.conf`. A missing file uses defaults; unknown keys and invalid values/colors/enums/skin ids fail startup. Live reload polls every ~500 ms, applies valid changes and keeps the last good config on errors. `[font]` tries an explicit TTF/OTF/TTC `path` first, then case-insensitive `family` match, then system discovery, falling back safely; `use_system = false` keeps the bitmap font.

```toml
padding = 10             # terminal content padding inside the pane (default 10)
[font]
size = 12                # default 12 logical px
use_system = true
family = "JetBrains Mono"  # optional family/filename match
path = "/usr/share/fonts/TTF/DejaVuSansMono.ttf" # TTF/OTF/TTC, wins
[ui]
skin = "kitty"           # built-in id or custom skins/<id>.toml
focus_ring = false       # true enables the blue active-pane focus ring (off by default)
pane_border = 0          # 0 = no pane outline (default); 1+ draws neutral borders
[ui.modules]             # omitted entries inherit the skin defaults
menu_bar = true
status_bar = true
sidebar = false
# tab_indicator = "dot"  # optional override: none | top | bottom/line | dot
[theme]
preset = "berlin"        # berlin default dark | london light | dracula | solarized-dark
```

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
cargo build --release && ./target/release/window
WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window
WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke
# expected smoke output: WINDOW_SMOKE_OK frames=2
```

## Layout (RFMT)
- `src/app/` — event loop, app state, menu/titlebar/overlay routing, frame composition, config application, skin registry/cycling, graphics and a11y.
- `src/config/` — TOML loading/validation, UI/font/theme/titlebar schema, polling reload, and `skin/` custom DTO, bounded loader and name resolution.
- `src/gpu/` — wgpu surface, multi-view blit pipeline, cached view textures, dirty uploads and alpha/opacity selection.
- `src/fonts_bridge.rs` — local `fonts` engine adapter with bitmap fallback.
- `src/input/` — key/mouse mapping, shortcuts, overlay keys and actions.
- `src/panes/` — split layout tree, focus order and zoom rectangles.
- `src/ui/` — chrome geometry (resolved `SkinDefinition`), menus, titlebar, tabs, selection/highlight, theme, palette, settings, overlay and a11y model.
- `src/clipboard.rs`, `src/session_bridge.rs`, `src/cli.rs`, `src/error.rs`, `src/hosts/` — clipboard, PTY bridge, options/errors, hosts.

## Build, test and dependencies
```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test   # 134 unit tests
```
`winit 0.30`, `wgpu 31`, `pollster`, `arboard`, `serde`, `toml`, and local staging crates `corvnox-session`, `corvnox-platform`, `corvnox-input`, `corvnox-render`, `corvnox-graphics`, `corvnox-skins`, `fonts`, `corvnox-kernel`, `corvnox-types`.

## Documentation and license
Bilingual docs: [`docs/README.md`](docs/README.md), [English](docs/en/00-index.md), [Español](docs/es/00-index.md). Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0 unless stated otherwise; code snippets inherit GPL-3.0-or-later.
