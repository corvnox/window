# window
Desktop GUI host for Corvnox Terminal. It owns the winit window/event loop,
wgpu presentation, interchangeable UI skins/modules and host keyboard/IME/focus
routing; terminal state, PTY transport and input encoding stay in `session`,
`platform`, `kernel` and `input`.
Linux is implemented: tabs, split panes with real layout and wgpu multi-view
rendering with cached per-view textures/bind groups and dirty-pane uploads,
modern anti-aliased RGBA chrome canvas with system sans UI font (`fonts`
`system_ui`), rounded pills/cards/traffic lights, soft shadows, actionable menu
headings with dropdowns, skin-driven titlebar/tabs (macOS Terminal, iTerm2,
kitty, PowerShell profiles from the local `skins` repo), attachable/detachable
titlebar, tab bar, actionable menu bar, status bar and sidebar modules,
themed software renderer with the local `fonts` engine and bitmap fallback,
local image protocol pipeline (iTerm2 OSC 1337, Sixel, Kitty graphics decoded
by local `corvnox-graphics` with quotas and composited under text via
`corvnox-render` `ImageLayer`, Kitty replies routed back to the PTY),
mouse/wheel, drag selection, clipboard copy/paste, zoom, fullscreen, IME/focus,
shortcuts, TOML config, command palette (`Ctrl+Shift+P`), settings modal
(`Ctrl+Shift+,`), theme presets plus token overrides, titlebar modes
(`native`/`custom`/`hidden`), best-effort transparency/opacity, parallel
rendering for multiple dirty panes when system glyphs are not used, and an
accessibility tree model. macOS/Windows hosts remain skeletons
(`src/hosts/{macos,windows}.rs`; packaging under `packaging/`).
Pending: real AT-SPI adapter, persisting settings back to `window.conf`,
compositor-dependent transparency/decorations that may require a restart,
animated images, macOS/Windows real backends, packaging wiring and startup bench.
## Configuration
TOML at `$XDG_CONFIG_HOME/corvnox/window.conf` or
`$HOME/.config/corvnox/window.conf`. A missing file uses defaults; unknown
keys, invalid values/colors/enums/skins fail startup. Live reload polls every
~500 ms, applies valid changes and keeps the last good config on errors.

```toml
[ui]
skin = "kitty"          # macos-terminal | iterm2 | kitty | powershell
[ui.modules]            # omitted entries inherit the skin defaults
menu_bar = true
status_bar = true
sidebar = false
```

Full schema and shortcuts: [Usage](docs/en/03-usage.md).

## Run
```sh
cd /home/x/github/corvnox/window
cargo run --release
# or build once:
cargo build --release && ./target/release/window
# force Wayland:
WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window
```

Smoke check:

```sh
WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke
# expected: WINDOW_SMOKE_OK frames=2
```

## Layout (RFMT)
- `src/app/` — event loop, mutable app state, menu/titlebar/overlay routing,
  frame composition, config application, graphics pipeline and a11y snapshots.
- `src/config/` — TOML loading/validation, skin/module/font/UI/titlebar schema,
  theme presets/overrides and polling live-reload helper.
- `src/gpu/` — wgpu surface, multi-view blit pipeline, cached view textures,
  dirty uploads and alpha/opacity selection.
- `src/fonts_bridge.rs` — local `fonts` engine adapter with bitmap fallback.
- `src/input/` — key/mouse mapping, shortcuts, overlay keys and actions.
- `src/panes/` — split layout tree, focus order and zoom rectangles.
- `src/ui/` — chrome/module geometry, menu bar, skin titlebar, tab strip,
  selection/highlight, theme tokens, palette, settings, overlay and
  accessibility tree model.
- `src/clipboard.rs`, `src/session_bridge.rs`, `src/cli.rs`, `src/error.rs` —
  bounded clipboard, direct `SessionHost`/PTY bridge, options and typed errors.
- `src/hosts/` — Linux implementation and macOS/Windows skeletons.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test   # 115 unit tests
```

## Dependencies

`winit 0.30`, `wgpu 31`, `pollster`, `arboard`, `serde`, `toml`, and local
staging crates `corvnox-session`, `corvnox-platform`, `corvnox-input`,
`corvnox-render`, `corvnox-graphics`, `corvnox-skins`, `fonts`,
`corvnox-kernel`, `corvnox-types`.

## Documentation

Bilingual docs: [`docs/README.md`](docs/README.md),
[English](docs/en/00-index.md), [Español](docs/es/00-index.md).

## License

Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0 unless stated otherwise; code snippets inherit GPL-3.0-or-later.
