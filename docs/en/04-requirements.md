# window — requirements

English | [Español](../es/04-requirements.md)

## Functional requirements

Current (implemented on Linux):

- FR-W1 Native window (winit `ApplicationHandler`) with resize, close, keyboard, IME commit and focus; titlebar modes `native`/`custom`/`hidden`, skin-driven controls/layout (traffic lights left on macOS/iTerm2, glyphs right on kitty/PowerShell), drag, double-click maximize, minimize/maximize/close; DPI scales cell metrics, padding and chrome.
- FR-W2 Tabs and split panes with real binary-tree layout; each pane owns a
  direct `SessionHost` + `UnixBackend`; PTY pump, replies/input and per-pane
  resize; focus borders and focus navigation.
- FR-W3 Themed software renderer output presented through wgpu with multi-view
  pane/chrome solids; textures, bind groups and sampler cached per `ViewId`,
  only dirty panes uploaded, parallel rendering for multiple dirty panes when
  system glyphs are not used; swapchain reconfigures safely.
- FR-W4 Tab strip visual, focus borders, mouse/wheel, drag selection with
  theme colors, clipboard copy selection-or-screen/paste (1 MiB cap) with
  unsafe-paste confirmation (CR/LF, control, >256 KiB), zoom, fullscreen and
  host shortcuts; kernel title/cwd/bell/OSC 52/notification/progress/shell
  mark/hyperlink events update bounded state without auto-open.
- FR-W5 TOML config at `$XDG_CONFIG_HOME/corvnox/window.conf`,
  `$HOME/.config/corvnox/window.conf` or `--config <path>`; defaults on missing
  file; ranges, colors, enums, unknown keys and skin-id syntax (`[a-z0-9_-]`,
  1..=64, alnum ends) validated; `[ui] skin` accepts built-ins or custom ids;
  theme presets + token overrides; `[ui.modules]` overrides; `[font] family`
  and `path` validated; `[clipboard]` OSC 52 write/read default `false`; live
  reload keeps last good config; settings commits persist atomically.
- FR-W6 Interchangeable skins: built-ins `macos-terminal`, `iterm2`, `kitty`,
  `powershell` remain the base with distinct titlebar height/control side/
  style, tab style, accent, menu labels and default modules. Custom skins load
  from `$XDG_CONFIG_HOME/corvnox/skins` (or `$HOME/.config/corvnox/skins`):
  top-level regular `*.toml` only, sorted, max 64 files of 64 KiB, kitty-default
  DTO `deny_unknown_fields`, `corvnox_skins` `FromStr` styles,
  `SkinDefinition::validate`; built-ins first, duplicates rejected, invalid/
  duplicate files skipped with warnings. Settings, palette, menu or
  `Ctrl+Alt+]`/`[` cycle registry order; unknown names warn and fall back to
  `kitty`. Chrome uses an anti-aliased RGBA canvas with rounded surfaces, soft
  shadows, vector icons and system sans UI font; menu bars match definition
  headings to built-in groups and resolve entries through the registry.
- FR-W7 Attachable/detachable modules: titlebar, tab bar, actionable menu bar, status bar and sidebar; toggled from settings, palette, menu bar or `Ctrl+Alt+H/T/M/S/B`; chrome layout reserves only attached modules.
- FR-W8 Local image protocols: kernel emits bounded OSC 1337/Sixel/Kitty
  payloads with cursor; `corvnox-graphics` locally decodes Base64/zlib/PNG/
  Sixel/Kitty/iTerm2 with LRU image/placement quotas; `corvnox-render`
  composites RGBA `ImageLayer`s beneath text/cursor; Kitty query replies return
  to the PTY; no external decode crates or network access.
- FR-W9 CLI help/version/smoke and `--config <path>`; `--smoke` verifies window
  + GPU + PTY + renderer; Linux implemented; macOS/Windows skeletons.
- FR-W10 Wired UX: command palette, settings modal (registry skin cycling and module fields), theme presets/overrides, best-effort opacity, system font engine selecting explicit `path`, then `family`, then discovery with bitmap fallback, accessibility tree model with cloned chrome geometry.

## Non-functional requirements

- NFR-W1 Rust 1.100, edition 2024, `#![forbid(unsafe_code)]`, clippy `-D warnings`.
- NFR-W2 Terminal/protocol logic stays out of `window`; deps only through public crates (`session`, `kernel`, `render`, `graphics`, `skins`, `fonts`).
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
- Clipboard copy/paste only on explicit user action; paste capped at 1 MiB
  and protected before PTY regardless of bracketed paste (CR/LF, control or
  >256 KiB need confirmation). OSC 52 write/read deny by default; write opt-in
  allows only `c`/`p`, strict base64 ≤1 MiB decoded, valid UTF-8, control/bidi
  stripped; read opt-in replies empty and never leaks clipboard text.
- Config validates ranges/keys/colors/enums/skin-id syntax; invalid startup
  fails; reload keeps last good config and reports first error per message.
  Custom skins are hostile input: bounded directory scan (64 files, 64 KiB,
  top-level regular files, no recursion/symlinks), `deny_unknown_fields`,
  kitty defaults, style parsing and `SkinDefinition::validate` reject control
  chars/oversized text/invalid geometry; skip warnings never panic; unknown
  runtime names fall back to `kitty` with a warning. Settings commits persist
  atomically (temp + rename, parent dirs, 0600 on Unix) to the active path and
  keep the last good file on write failure; cycling shortcuts stay memory-only.
- Transparency/decorations depend on compositor support and are best-effort;
  opaque fallback is safe. Parallel pane rendering is limited to >1 dirty pane
  without system glyphs. Accessibility exposes a pure tree model; AT-SPI
  adapter pending. `unsafe` forbidden in this crate; OS syscalls in `platform`.

## Coverage and gaps

- Tests: 180 unit tests across CLI, paste protection, kernel events, config
  (skins/modules/fonts/`[clipboard]`/persistence), UI chrome/menu/titlebar/
  confirm modal, overlays/palette/settings, accessibility, app state, graphics,
  GPU helpers and OSC 52 clipboard policy; `--smoke` reports
  `WINDOW_SMOKE_OK frames=2` for all built-ins/modules.
- Pending: real AT-SPI adapter, fd-based idle PTY wake, device-loss software
  fallback, startup bench, animated images, local file consent, macOS/Windows
  backends and packaging wiring.
