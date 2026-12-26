# window — requirements

English | [Español](../es/04-requirements.md)

## Functional requirements

Current (implemented on Linux):

- FR-W1 Native window (winit `ApplicationHandler`) with resize, close, keyboard,
  IME commit and focus; titlebar modes `native`/`custom`/`hidden`, skin-driven
  controls/layout (traffic lights left on macOS/iTerm2, glyphs right on
  kitty/PowerShell), drag, double-click maximize, minimize/maximize/close;
  DPI scales cell metrics, padding and chrome.
- FR-W2 Tabs and split panes with real binary-tree layout; each pane owns a
  direct `SessionHost` + `UnixBackend`; PTY pump, replies/input and per-pane
  resize; focus borders and focus navigation.
- FR-W3 Themed software renderer output presented through wgpu with
  multi-view pane/chrome solids; textures, bind groups and sampler cached per
  `ViewId`, only dirty panes uploaded, parallel rendering for multiple dirty
  panes when system glyphs are not used; swapchain reconfigures safely.
- FR-W4 Tab strip visual, focus borders, mouse/wheel, drag selection with
  theme colors, clipboard copy selection-or-screen/paste (1 MiB cap), zoom,
  fullscreen and host shortcuts.
- FR-W5 TOML config at `$XDG_CONFIG_HOME/corvnox/window.conf` or
  `$HOME/.config/corvnox/window.conf`; defaults on missing file; ranges,
  colors, enums, unknown keys and skins validated; theme presets + token
  overrides; `[ui] skin` and `[ui.modules]` overrides; live reload keeps last
  good config.
- FR-W6 Interchangeable skins: `macos-terminal`, `iterm2`, `kitty`,
  `powershell` with distinct titlebar height/control side/style, tab style,
  accent, menu labels and default modules; switchable from settings, palette,
  menu bar or `Ctrl+Alt+]`/`[`. Chrome uses an anti-aliased RGBA canvas with
  rounded surfaces, soft shadows, vector icons and the system sans UI font;
  menu bars render skin headings with clickable dropdown panels.
- FR-W7 Attachable/detachable modules: titlebar, tab bar, actionable menu bar,
  status bar and sidebar; toggled from settings, palette, menu bar or
  `Ctrl+Alt+H/T/M/S/B`; chrome layout reserves only attached modules.
- FR-W8 Local image protocols: kernel emits bounded OSC 1337/Sixel/Kitty
  payloads with cursor; `corvnox-graphics` locally decodes Base64/zlib/PNG/
  Sixel/Kitty/iTerm2 with LRU image/placement quotas; `corvnox-render`
  composites RGBA `ImageLayer`s beneath text/cursor; Kitty query replies return
  to the PTY; no external decode crates or network access.
- FR-W9 CLI help/version/smoke; `--smoke` verifies window + GPU + PTY +
  renderer; Linux implemented; macOS/Windows skeletons.
- FR-W10 Wired UX: command palette, settings modal (skin and module fields),
  theme presets/overrides, best-effort opacity, system font engine with bitmap
  fallback, accessibility tree model.

## Non-functional requirements

- NFR-W1 Rust 1.100, edition 2024, `#![forbid(unsafe_code)]`, clippy `-D warnings`.
- NFR-W2 Terminal/protocol logic stays out of `window`; deps only through
  public crates (`session`, `kernel`, `render`, `graphics`, `skins`, `fonts`).
- NFR-W3 GPU resources reconfigure safely; no panics on user input; bounded
  session queues/backpressure from `session`; graphics quotas from `graphics`.
- NFR-W4 Bilingual docs EN/ES, SPDX headers, RFMT layout.

## Limits and security

- Grid derives from pixels/cell metrics; fallback `cell_width`/`cell_height`
  (default 8x16, zoom 12x24/16x32, DPI-scaled) or system font metrics; clamped
  to >= 1 and `u16::MAX`; PTY resize uses clamped per-pane grid.
- Terminal output remains untrusted; `window` never executes OSC side effects,
  links or files. Image payloads are bounded by parser limits, kernel policy
  (`max_graphics_bytes` 8 MiB), and graphics quotas (64 MiB images, 8192 px,
  256 images, 1024 placements, 16 MiB payload); malformed input never panics.
- Clipboard only on explicit user action; copy reads selection or visible
  screen text; paste capped at 1 MiB.
- Config validates ranges/keys/colors/enums/skins; invalid startup fails;
  reload keeps last good config and reports first error per message. Settings
  apply in memory only; writing back to `window.conf` is pending.
- Transparency/decorations depend on compositor support and are best-effort;
  opaque fallback is safe. Parallel pane rendering is limited to >1 dirty pane
  without system glyphs. Accessibility exposes a pure tree model; AT-SPI
  adapter pending. `unsafe` forbidden in this crate; OS syscalls in `platform`.

## Coverage and gaps

- Tests: 115 unit tests across input, panes, config (skins/modules), UI chrome,
  menu, skin titlebar, selection, overlays/palette/settings, accessibility,
  app state, graphics pipeline kernel→store→render, GPU helpers and clipboard.
  `--smoke` reports `WINDOW_SMOKE_OK frames=2`, verified for all four skins and
  menu/status/sidebar modules.
- Pending: real AT-SPI adapter, persisting settings to `window.conf`, device-
  loss software fallback, startup bench, animated image scheduling, local file
  consent flow, macOS/Windows real backends and packaging wiring.
