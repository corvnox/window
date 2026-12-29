# window — specification

English | [Español](../es/01-specification.md)

## RFMT layout

- `src/lib.rs` — wiring and public re-exports only; `#![forbid(unsafe_code)]`.
- `src/app/{mod.rs,state/{mod.rs,input.rs,render.rs,paint.rs,paste_paint.rs,config.rs,events.rs,graphics.rs,a11y.rs,ids.rs,skin.rs}}`
  — winit `ApplicationHandler`, startup, window events, menu/titlebar/overlay
  routing, frame composition, skin registry/cycling, config application,
  kernel `CoreEvent` handling, paste modal painting, per-pane graphics pumping
  and accessibility snapshots.
- `src/config/{mod.rs,ui.rs,theme.rs,clipboard.rs,persist.rs,reload.rs,skin/{mod.rs,dto.rs,load.rs,resolve.rs}}`
  — TOML load/validation, `[ui] skin`/`[ui.modules]`, font/UI/titlebar/theme
  schema, `[clipboard]` policy (both switches default `false`), atomic
  settings persistence, ~500 ms polling reload, custom skin TOML DTO
  (kitty defaults, `deny_unknown_fields`, `corvnox_skins` style parsing),
  bounded sorted loader and registry resolution with kitty fallback.
- `src/clipboard/{mod.rs,system.rs,osc52.rs,paste.rs}` — lazy OS clipboard with
  1 MiB text cap, strict bounded OSC 52 base64 decode/sanitize/policy, and
  paste risk classification (CR/LF, control chars, 256 KiB direct cap).
- `src/gpu/{mod.rs,presenter.rs,shader.wgsl}` — wgpu instance/surface/device,
  blit pipeline, per-`ViewId` texture/bind-group cache, dirty uploads and
  alpha-mode/opacity selection.
- `src/fonts_bridge.rs` — local `fonts` engine adapter with bitmap fallback.
- `src/input/{mod.rs,keymap.rs,shortcuts.rs,mouse.rs,actions.rs,keys.rs}` —
  winit → `corvnox_input` mapping, shortcuts, overlay keys and actions.
- `src/panes/{layout,splits,focus,zoom,mod}.rs` — split layout tree, focus and
  zoom rectangles.
- `src/ui/{chrome/{mod,geometry}.rs,menu,tabs,titlebar,selection,highlight,text,theme,overlay,palette,paste_confirm,settings,accessibility,screen_source,mod}.rs`
  — cloneable `ChromeGeometry` holding the resolved `SkinDefinition`,
  skin-driven titlebar hit-testing, menu headings/registry entries, tab strip,
  selection, theme, palette, settings, paste confirmation, overlay and
  accessibility models.
- `src/session_bridge.rs`, `src/cli.rs`, `src/error.rs`, `src/main.rs`,
  `src/hosts/` — session bridge (including protocol replies), CLI
  (`--config <path>`, `--smoke`, help/version), errors and hosts (Linux
  implemented; macOS/Windows skeletons).

## Runtime flow

1. `run`: resolves `--config` or the default path, loads config, starts the
   matching polling reloader, creates event loop and window; the path is stored
   on `AppState` for settings persistence.
2. `resumed`: creates window (native decorations only in `native` mode), derives
   metrics/glyphs and skin/module chrome layout, spawns the PTY session, creates
   wgpu presenter and per-pane `GraphicsStore`.
3. Events: overlays consume keys first (paste confirmation: Enter/`y` confirms,
   Esc/`n` cancels); shortcuts resolve to actions; menu bar clicks map
   `MenuCommand` → `Action`; titlebar/menu hits are consumed before terminal
   input; `Ime::Commit`/`Focused` go to the PTY; `Resized` reconfigures
   swapchain, grids and graphics cell size.
4. `about_to_wait`: bounded pane pump; drains kernel events per pane, routes
   graphics/scroll to `GraphicsStore`, handles title/cwd/bell/OSC 52/notification/
   progress/shell-mark/hyperlink metadata, writes protocol replies to the PTY
   and marks dirty panes; every ~500 ms applies valid live config (skins,
   modules, theme, fonts, chrome, title, opacity) or logs the first reload
   error and keeps the last good config. Control flow uses an ~8 ms deadline
   only within 250 ms of PTY/input activity, otherwise the reload deadline;
   input/redraw events wake immediately.
5. `RedrawRequested`: builds per-pane `ImageLayer`s, renders dirty panes with
   `corvnox-render` image composition, paints menu/titlebar/tab/sidebar/status
   chrome (including cwd/progress/bell/note details) and overlays, presents
   cached `ViewId` views.

## Contracts and boundaries

- No terminal protocol or screen state here; `session`/`kernel` own them. The
  kernel only forwards raw bounded payloads; decoding lives in
  `corvnox-graphics`; UI profiles/geometry live in `corvnox-skins`.
- No unsafe in this crate; winit/wgpu encapsulate platform internals.
- Input is encoded only through `corvnox-input` via `session`.
- OSC 52 writes are denied by default; opt-in accepts only `c`/`p`, strictly
  decodes base64 with a 1 MiB decoded cap, rejects invalid UTF-8 and strips
  controls/bidi. Reads never leak clipboard text: no reply by default, or an
  explicit empty selection when `osc52_read = true`.
- Paste protection runs before the PTY regardless of bracketed paste: CR/LF,
  control characters or payloads over 256 KiB require confirmation; safe
  single-line text pastes directly; right click opens Copy/Paste/Select screen (or pastes directly with `right_click_paste`) and `copy_on_select` copies finished drags. Hyperlinks are validated (http/https/mailto)
  and stored bounded without auto-open.
- Titles/labels/notifications/cwd/hyperlinks are sanitized and capped on the
  host side; bell requests user attention; notifications stay in status/a11y,
  never system chrome.
- Config rejects unknown keys, out-of-range values, non-`#rrggbb` colors,
  invalid enums and bad skin ids; reload keeps the last valid config.
  Settings-modal commits are validated, round-tripped and written atomically
  (sibling temp + rename, parent dirs, 0600 on Unix) only when a path is set;
  write failures keep the last good file. Cycling shortcuts stay memory-only.
- Accessibility tree is a pure deterministic model; AT-SPI adapter pending.
  Background PTY output while fully idle waits for the next idle wake because
  the current winit loop has no fd-wait integration.

## Current Linux scope

Tabs, splits, focus borders, TOML config/theme with live reload, `--config` and settings persistence, clipboard policy, paste protection, kernel events, built-in/disk custom skins, image pipeline, DPI, mouse/wheel, customizable scrollbar, customizable tab font/padding, context menu, zoom, fullscreen, shortcuts, palette, settings, titlebar modes, best-effort opacity, local font engine (bitmap fallback) and accessibility model are wired. Pending: real AT-SPI adapter, fd idle PTY wake, macOS/Windows backends, packaging, animation scheduling and startup bench.
