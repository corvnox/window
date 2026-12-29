# window — requirements
English | [Español](../es/04-requirements.md)
## Functional requirements
Current (implemented on Linux):
- FR-W1 Native window (winit `ApplicationHandler`) with resize, close, keyboard, IME commit
  and focus; titlebar modes `native`/`custom`/`hidden`, skin-driven controls/layout, drag,
  double-click maximize, minimize/maximize/close; DPI scales metrics, padding and chrome.
- FR-W2 Tabs and split panes with binary-tree layout; each pane owns a direct `SessionHost` +
  `UnixBackend`; PTY pump, replies/input and per-pane resize; focus borders and navigation.
- FR-W3 GPU path split in `src/gpu/{presenter,compositor,material,scene,shaders}/`: offscreen
  premultiplied RGBA sRGB scene cleared with `background_opacity`, panes via `surface.rgba()`
  source-over, chrome overlay, separable internal glass blur only under translucent chrome,
  effects between scene and present; cached per-`ViewId` textures/bind groups, dirty uploads,
  parallel rendering for >1 dirty pane without system glyphs; present applies global opacity and
  premultiplied alpha on Wayland (opaque fallback); materials use `corvnox-platform::window_material`
  with hints/fallback and never fail startup.
- FR-W4 Tab strip with `+` new-tab and per-tab close buttons (geometry/hit-test in
  `src/ui/tabs.rs`, clicks in `src/app/state/tab_buttons.rs`: `+` creates, close closes that tab
  or exits on the last, slot activates; strip consumes clicks); mouse/wheel, drag selection with
  theme colors, clipboard copy selection-or-screen/paste (1 MiB cap) with unsafe-paste
  confirmation, zoom, fullscreen and shortcuts; kernel `CoreEvent`s update bounded state.
- FR-W5 TOML config at `$XDG_CONFIG_HOME/corvnox/window.conf`,
  `$HOME/.config/corvnox/window.conf` or `--config <path>`; defaults on missing file;
  ranges/colors/enums/unknown keys/skin-id validated; `[ui.window]` (`background =
  solid|transparent|blur|acrylic|mica|vibrancy`, `opacity` 0.0..=1.0 background layer, `blur`,
  `transparent_cells`), `[ui.window.transparency]` (`respect_reduced_transparency`,
  `fallback = solid|dim|none`, `prefer`), `[ui.rendering]` (`prefer_font` default false,
  `box_drawing`/`block_elements`/`braille` default true geometric sprites), `[ui.tabs]` (`show_new_button`, `show_close_button`), `[effects]` (`enabled`,
  `shaders` max 16 names 1..=64 chars, `shader_dir`, `allow_user_shaders`, `animation_step_ms`
  1..=1000), top-level `opacity` 0.2..=1.0 global multiplier; live reload keeps last good;
  settings commits persist atomically.
- FR-W6 Interchangeable skins: built-ins `macos-terminal`, `iterm2`, `kitty`, `powershell`;
  custom skins from `$XDG_CONFIG_HOME/corvnox/skins` (or `$HOME/.config/corvnox/skins`) with
  bounded regular-file scans (max 64 files, 64 KiB), kitty-default `deny_unknown_fields` DTO,
  style parsing and validation; built-ins first, duplicates rejected, invalid skipped with
  warnings, unknown names fall back to `kitty`; anti-aliased RGBA chrome canvas with rounded
  surfaces, shadows, vector icons and system sans font.
- FR-W7 Attachable/detachable modules: titlebar, tab bar, actionable menu bar, status bar and
  sidebar; toggled from settings, palette, menu bar or `Ctrl+Alt+H/T/M/S/B`; layout reserves
  only attached modules.
- FR-W8 Local image protocols: kernel emits bounded OSC 1337/Sixel/Kitty payloads with cursor;
  `corvnox-graphics` decodes locally with LRU quotas; `corvnox-render` composites RGBA
  `ImageLayer`s beneath text/cursor; Kitty replies return to PTY; no external decode or network.
- FR-W9 CLI help/version/smoke and `--config <path>`; `--smoke` verifies window + GPU + PTY +
  renderer; host material dispatch in `src/hosts/{mod,linux,windows,macos}.rs`; macOS/Windows
  hosts are skeletons.
- FR-W10 Wired UX: palette, settings, theme presets/overrides, opacity, system font engine
  (`path` -> `family` -> discovery) with bitmap fallback feeding `[ui.rendering]` (including
  `prefer_font`) to `RenderOptions`, accessibility model, live-reloadable material/glass/opacity policy.
- FR-W11 Material policy: `[ui.window]` maps to `MaterialRequest` (`prefer` -> background/`blur`
  -> reduced transparency -> capability -> fallback). Linux is a pure env probe: Hyprland/KWin
  compositor blur with hint, GNOME/Sway/Wayland/X11 transparency only, empty env solid,
  `reduced_transparency = false`, no rule edits; Windows DWM adapter (`cfg(windows)`); macOS
  vibrancy pending with honest solid fallback; one diagnostic logged per change.
- FR-W12 Effects: bounded kitty-compatible `.pipeline` subset (`textures a b persist`, `var`,
  groups, `shaders`, animation directives, `attach`, `output_texture`), events
  `cursor-trail-move`/`bell`/`focus-in`/`focus-out`/`user:<name>`, WGSL `effect_main` over the
  `FxData`/`fx` prelude (`fx_backbuffer/fx_a/fx_b/fx_persist/fx_sampler`), typed `var`
  substitution of `const NAME: <type> = ...;` (group wins), user dir `shader_dir` or XDG/HOME
  `corvnox/shaders`, embedded `x-trail` (x-lightning port with `BOLT_*`/`SPARK_*`), invalid
  entries skipped with warnings, zero GPU cost when `enabled = false` or `shaders = []`;
  cursor-trail state/events/deadline in `src/app/state/effects.rs`.
## Non-functional requirements
- NFR-W1 Rust 1.100, edition 2024, `#![forbid(unsafe_code)]`, clippy `-D warnings`.
- NFR-W2 Terminal/protocol logic stays out of `window`; deps only through public crates
  (`session`, `platform`, `kernel`, `render`, `graphics`, `skins`, `fonts`).
- NFR-W3 GPU resources reconfigure safely; no panics on user input; bounded session
  queues/backpressure from `session`; quotas from `graphics`; effects/glass work skipped when off.
- NFR-W4 Bilingual docs EN/ES, SPDX headers, RFMT layout.
## Limits and security
- Grid derives from pixels/cell metrics (fallback 8x16, zoom 12x24/16x32, DPI-scaled) or system
  font metrics; clamped to >= 1 and `u16::MAX`; PTY resize uses the clamped per-pane grid.
- Terminal output remains untrusted; `window` never executes OSC side effects, links or files.
  Image payloads are bounded by parser limits, kernel policy (`max_graphics_bytes` 8 MiB) and
  graphics quotas; malformed input never panics.
- Clipboard copy/paste is user-explicit; paste capped at 1 MiB and protected before PTY
  regardless of bracketed paste. OSC 52 write/read deny by default; write opt-in allows only
  `c`/`p`, strict base64 ≤1 MiB decoded, valid UTF-8, control/bidi stripped; read opt-in replies
  empty and never leaks clipboard text.
- Skins and shaders are hostile input: skins use bounded scans (64 files, 64 KiB, regular
  top-level, no recursion/symlinks), `deny_unknown_fields` and validation; shaders/pipelines
  allow only regular files (no symlinks), max 64 pipelines and 256 KiB per file plus parser
  limits (16 groups, 8 shaders/group, 64 vars/scope, 256 total, 4096-byte lines, finite numbers,
  durations ≤24 h); invalid items are skipped with warnings and never panic. Settings writes are
  atomic temp+rename (parent dirs, 0600 Unix) and keep the last good file on failure.
- Window materials never fail startup: opaque solid fallback is always safe, Linux never edits
  compositor rules, Wayland blur/hints are compositor-owned, Windows DWM failures fall back to
  solid. Internal glass runs only under chrome and is disabled by opaque surfaces or reduced
  fallback.
- Parallel pane rendering is limited to >1 dirty pane without system glyphs. Accessibility
  exposes a pure tree model; AT-SPI adapter pending. `unsafe` is forbidden in this crate; OS
  syscalls/FFI live in `platform`/winit/wgpu.
## Coverage and gaps
- Tests: unit tests across CLI, paste protection, kernel events, config (skins/modules/fonts/
  `[ui.window]`/`[ui.rendering]`/`[ui.tabs]`/`[effects]`/`[clipboard]`/persistence), UI chrome/
  menu/titlebar/tab buttons, confirm modal, overlays/palette/settings, accessibility, app state
  (cursor trail, tab-button math), graphics, GPU/material helpers, effects parser/loader/
  scheduler/runtime and OSC 52 policy; `--smoke` reports `WINDOW_SMOKE_OK frames=2`.
- Pending: real AT-SPI adapter, fd-based idle PTY wake, device-loss software fallback, startup
  bench, animated images, local file consent, real macOS/Windows backends, macOS vibrancy, packaging.
