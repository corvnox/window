# window — specification

English | [Español](../es/01-specification.md)

## RFMT layout

- `src/lib.rs` — wiring and public re-exports only; `#![forbid(unsafe_code)]`.
- `src/app/{mod.rs,state/{mod.rs,input.rs,render.rs,paint.rs,config.rs,graphics.rs,a11y.rs,ids.rs}}`
  — winit `ApplicationHandler`, startup, window events, menu/titlebar/overlay
  routing, frame composition, skin/module config application, per-pane graphics
  store pumping and accessibility snapshots.
- `src/config/{mod.rs,ui.rs,theme.rs,reload.rs}` — TOML load/validation, skin
  and module schema (`[ui] skin`, `[ui.modules]`), font/UI/titlebar schema,
  theme presets/overrides and ~500 ms polling reload keeping the last good config.
- `src/gpu/{mod.rs,presenter.rs,shader.wgsl}` — wgpu instance/surface/device,
  blit pipeline, per-`ViewId` texture/bind-group cache, dirty uploads and
  alpha-mode/opacity selection.
- `src/fonts_bridge.rs` — local `fonts` engine adapter with bitmap fallback.
- `src/input/{mod.rs,keymap.rs,shortcuts.rs,mouse.rs,actions.rs,keys.rs}` —
  winit → `corvnox_input` mapping, shortcuts (including `Ctrl+Alt+...` skin and
  module bindings), overlay keys and actions; unit-tested.
- `src/panes/{layout,splits,focus,zoom,mod}.rs` — split layout tree, focus and
  zoom rectangles.
- `src/ui/{chrome,menu,tabs,titlebar,selection,highlight,text,theme,overlay,palette,settings,accessibility,screen_source,mod}.rs`
  — pure chrome geometry (menu/titlebar/tab/status/sidebar), skin-driven
  titlebar hit-testing, menu bar layout, tab strip, selection, theme, palette,
  settings (skin + module fields), overlay and accessibility tree models.
- `src/session_bridge.rs`, `src/clipboard.rs`, `src/cli.rs`, `src/error.rs`,
  `src/main.rs`, `src/hosts/` — session bridge (including protocol replies),
  clipboard, CLI/errors and hosts (Linux implemented; macOS/Windows skeletons).

## Runtime flow

1. `run`: loads config, starts polling reload, creates event loop and window.
2. `resumed`: creates window (native decorations only in `native` mode), derives
   metrics/glyphs and skin/module chrome layout, spawns the PTY session, creates
   wgpu presenter and per-pane `GraphicsStore`.
3. Events: overlays consume keys first; shortcuts resolve to actions; menu bar
   clicks map `MenuCommand` → `Action`; text-titlebar/menu hits are consumed
   before terminal input; `Ime::Commit`/`Focused` go to the PTY; `Resized`
   reconfigures swapchain, grids and graphics cell size.
4. `about_to_wait`: bounded pane pump; drains kernel events per pane, routes
   `CoreEvent::Graphics` payloads into the pane's `GraphicsStore`, writes
   protocol replies back to the PTY and marks dirty panes; every ~500 ms
   applies valid live config (skins, modules, theme, fonts, chrome, title,
   opacity) or logs the first reload error and keeps the last good config.
5. `RedrawRequested`: builds per-pane `ImageLayer`s from graphics placements,
   renders dirty panes with `corvnox-render` image composition (text/cursor on
   top), paints menu/titlebar/tab/sidebar/status chrome and overlays, presents
   cached `ViewId` views.

## Contracts and boundaries

- No terminal protocol or screen state here; `session`/`kernel` own them. The
  kernel only forwards raw bounded graphics payloads; decoding lives in
  `corvnox-graphics`; UI profiles/geometry live in `corvnox-skins`.
- No unsafe in this crate; winit/wgpu encapsulate platform internals.
- Input is encoded only through `corvnox-input` via `session`.
- Config rejects unknown keys, out-of-range values, non-`#rrggbb` colors,
  invalid enums and unknown skins; reload keeps the last valid config.
- Accessibility tree is a pure deterministic model; AT-SPI adapter pending.
  Settings apply in memory; persisting to `window.conf` is pending.
- Transparency/opacity and decorations are compositor-dependent and best-effort.

## Current Linux scope

Tabs, splits, focus borders, TOML config/theme with live reload, skins and UI
modules, image protocol pipeline, DPI, clipboard, mouse/wheel, zoom,
fullscreen, shortcuts, palette, settings, titlebar modes, best-effort opacity,
local font engine (bitmap fallback) and accessibility model are wired. Pending:
real AT-SPI adapter, settings persistence, macOS/Windows backends, packaging,
animation scheduling and startup bench.
