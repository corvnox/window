# window — specification

English | [Español](../es/01-specification.md)

## RFMT layout

- `src/lib.rs` — wiring and public re-exports only; `#![forbid(unsafe_code)]`.
- `src/app/{mod.rs,state/{mod.rs,input.rs,render.rs,paint.rs,config.rs,graphics.rs,a11y.rs,ids.rs,skin.rs}}`
  — winit `ApplicationHandler`, startup, window events, menu/titlebar/overlay
  routing, frame composition, skin registry/active definition/cycling helpers,
  config application, per-pane graphics store pumping and accessibility snapshots.
- `src/config/{mod.rs,ui.rs,theme.rs,reload.rs,skin/{mod.rs,dto.rs,load.rs,resolve.rs}}`
  — TOML load/validation, `[ui] skin` string + `[ui.modules]`, font/UI/titlebar
  schema, theme presets/overrides, ~500 ms polling reload, custom skin TOML DTO
  (kitty defaults, `deny_unknown_fields`, `corvnox_skins` style parsing),
  bounded sorted directory loader and registry name resolution with kitty fallback.
- `src/gpu/{mod.rs,presenter.rs,shader.wgsl}` — wgpu instance/surface/device,
  blit pipeline, per-`ViewId` texture/bind-group cache, dirty uploads and
  alpha-mode/opacity selection.
- `src/fonts_bridge.rs` — local `fonts` engine adapter with bitmap fallback.
- `src/input/{mod.rs,keymap.rs,shortcuts.rs,mouse.rs,actions.rs,keys.rs}` —
  winit → `corvnox_input` mapping, shortcuts (including `Ctrl+Alt+...` skin and
  module bindings), overlay keys and actions; unit-tested.
- `src/panes/{layout,splits,focus,zoom,mod}.rs` — split layout tree, focus and
  zoom rectangles.
- `src/ui/{chrome/{mod,geometry}.rs,menu,tabs,titlebar,selection,highlight,text,theme,overlay,palette,settings,accessibility,screen_source,mod}.rs`
  — cloneable `ChromeGeometry` holding the resolved `SkinDefinition`,
  skin-driven titlebar hit-testing, `SkinDefinition` menu headings (matched to
  built-in groups) + registry menu entries, tab strip, selection, theme,
  palette, settings (registry skin cycling + module fields), overlay and
  accessibility models.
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
- Defaults: padding 10, font size 12, theme Berlin (monochrome dark; London is monochrome light), pane borders and focus ring disabled by default (`[ui] pane_border = 0`, `focus_ring = false`; `pane_border = 1+`/`focus_ring = true` enable them). Config rejects unknown keys, out-of-range values, non-`#rrggbb` colors,
  invalid enums and syntactically invalid skin ids; reload keeps the last valid
  config. Font `[font] family`/`path` are validated printable/bounded and
  resolved path → family → system discovery with fallback.
- Built-in `SkinId`/`profile` remain the base. Custom `*.toml` skins load at
  startup from `$XDG_CONFIG_HOME/corvnox/skins` (or `$HOME/.config/corvnox/skins`),
  sorted top-level regular files only (no recursion/symlinks), max 64 files of
  64 KiB; DTO uses kitty defaults + `deny_unknown_fields`, style strings use
  `corvnox_skins` `FromStr`, and `SkinDefinition::validate` bounds names,
  labels, control chars, menu labels and geometry. Built-ins register first;
  duplicates (including built-in names) are rejected. Invalid/duplicate files
  are skipped with warnings; unknown runtime skin names warn and fall back to
  `kitty`. Cycling walks registry order (built-ins then custom).
- Accessibility tree is a pure deterministic model; AT-SPI adapter pending.
  Settings apply in memory; persisting to `window.conf` is pending.
- Transparency/opacity and decorations are compositor-dependent and best-effort.

## Current Linux scope

Tabs, splits, focus borders, TOML config/theme with live reload, built-in and
disk-loaded custom skins with UI modules, image protocol pipeline, DPI,
clipboard, mouse/wheel, zoom, fullscreen, shortcuts, palette, settings,
titlebar modes, best-effort opacity, local font engine (bitmap fallback) and
accessibility model are wired. Pending: real AT-SPI adapter, settings
persistence, macOS/Windows backends, packaging, animation scheduling and
startup bench.
