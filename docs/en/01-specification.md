# window — specification
English | [Español](../es/01-specification.md)
## RFMT layout
- `src/lib.rs` — wiring and public re-exports only; `#![forbid(unsafe_code)]`.
- `src/app/{mod.rs,state/{mod.rs,input.rs,render.rs,paint.rs,paste_paint.rs,config.rs,events.rs,graphics.rs,effects.rs,tab_buttons.rs,a11y.rs,ids.rs,skin.rs}}`
  — winit `ApplicationHandler`, startup, window events, menu/titlebar/overlay
  routing, frame composition, skin registry/cycling, config application, kernel
  `CoreEvent` handling, paste painting, graphics pumping, cursor-trail
  state/events/deadlines, tab-strip button clicks, accessibility snapshots.
- `src/config/{mod.rs,ui.rs,theme.rs,clipboard.rs,effects.rs,persist.rs,reload.rs,skin/{mod.rs,dto.rs,load.rs,resolve.rs}}`
  — TOML schema/validation (`[ui.window]`/`[ui.window.transparency]`,
  `[ui.rendering]`, `[ui.tabs]`, `[effects]`, `[clipboard]`), atomic persistence, reload,
  custom skin DTO/loader/registry.
- `src/clipboard/{mod.rs,system.rs,osc52.rs,paste.rs}` — lazy OS clipboard (1 MiB
  cap), strict bounded OSC 52 base64/policy, paste risk classification.
- `src/gpu/{mod.rs,compositor/{mod,pipeline,blur,target}.rs,presenter/{mod,effects,present_pass,surface}.rs,material/{mod,policy,log}.rs,scene/{mod,cache,frame}.rs,shaders/*.wgsl}`
  — offscreen premultiplied `Rgba8UnormSrgb` scene, view cache/dirty uploads, chrome
  overlay, separable glass blur, effects stage, present pass, alpha policy, material log.
- `src/effects/{mod,error,loader,pipeline,prelude,runtime,scheduler,vars,builtins}`
  — bounded kitty-compatible `.pipeline` parser/model, typed `var`, loader, WGSL
  prelude, GPU chain, animation scheduler.
- `src/fonts_bridge.rs` — local `fonts` adapter with bitmap fallback;
  `src/input/{mod,keymap,shortcuts,mouse,actions,keys}.rs`, `src/panes/` — winit
  → `corvnox_input` mapping, actions, split layout/focus/zoom.
- `src/ui/{chrome/{mod,geometry}.rs,menu,tabs,titlebar,selection,highlight,text,theme,overlay,palette,paste_confirm,settings,accessibility,screen_source,mod}.rs`
  — `ChromeGeometry`, titlebar hit-testing, menus, tab-strip geometry
  (`TabBarGeometry`, `TabSlotGeometry`, `TabBarHit`), overlays and a11y.
- `src/session_bridge.rs`, `src/cli.rs`, `src/error.rs`, `src/main.rs`, `src/hosts/{mod,linux,windows,macos}.rs`
  — session bridge, CLI (`--config`, `--smoke`), errors, host labels, material dispatch.
## Runtime flow
1. `run`: resolves `--config`/default path, loads config, starts reloader, creates
   event loop/window using the transparency hint from `window_needs_transparency`.
2. `resumed`: creates window (native decorations only in `native` mode), applies
   the resolved material via `hosts::apply_window_material`, derives
   metrics/glyphs/chrome, spawns PTY, builds `GpuPresenter` (background/global
   opacity, material state, effects config) and per-pane `GraphicsStore`.
3. Events: overlays consume keys first; shortcuts resolve to actions; menu/tab
   strip/titlebar hits are consumed before terminal input. Tab strip left press:
   `+` runs `NewTab`, a close icon closes that tab (last tab exits), a slot
   activates it. `Ime::Commit`/`Focused` and `FocusIn`/`FocusOut`/bell map to
   PTY/materials/effects; `Resized` reconfigures swapchain, grids and effects.
4. `about_to_wait`: drains kernel events per pane, routes graphics/metadata and
   marks dirty panes; every ~500 ms applies live config (skins, modules, theme,
   fonts, rendering options, tabs, `[ui.window]`, `[effects]`) or keeps the last
   good one. Wake deadline is ~8 ms near activity, else reload, plus effects deadline.
5. `RedrawRequested`: renders dirty panes, builds chrome canvas, uploads
   `FrameView`s (pane RGBA + chrome) and composites offscreen: clear = theme
   background premultiplied by `background_opacity`; panes source-over via
   `surface.rgba()`; internal glass blur under chrome only when enabled; optional
   effect chain; present applies global opacity and premultiplied alpha.
## Contracts and boundaries
- No terminal protocol or screen state here; `session`/`kernel` own them. Kernel
  forwards bounded payloads; decoding in `corvnox-graphics`; UI profiles in
  `corvnox-skins`. No `unsafe`; input via `corvnox-input`/`session` only.
- OSC 52 writes denied by default; opt-in accepts only `c`/`p`, strict base64
  ≤1 MiB, UTF-8, strips controls/bidi; reads never leak text. Paste protection
  precedes PTY for CR/LF/control/>256 KiB; single-line printable text pastes
  directly; `right_click_paste`/`copy_on_select` honored; hyperlinks validated
  and stored bounded.
- Titles/cwd/notifications/hyperlinks sanitized and capped; bell requests
  attention; notifications stay in status/a11y. Config rejects unknown keys,
  ranges, non-`#rrggbb`, bad enums and skin ids; reload keeps last valid; settings
  writes are atomic temp+rename (parent dirs, 0600 Unix) and failures keep the
  last good file; cycling shortcuts stay memory-only.
- Window materials: `[ui.window]` maps to `corvnox_platform::window_material`
  (`background`, `blur`, `transparency.{respect_reduced_transparency,fallback,prefer}`);
  resolution `prefer` -> background/`blur` -> reduced transparency -> capability
  -> fallback. Linux env probe reports Hyprland/KWin compositor blur with hint,
  others transparency only, `reduced_transparency=false`, never edits compositor
  rules; Windows uses the DWM adapter; macOS vibrancy is pending and returns
  solid with a reason. Material state logs one diagnostic on change.
- Background `opacity` (0.0..=1.0) clears the scene; global `opacity`
  (0.2..=1.0) multiplies in present. Opaque surfaces and reduced solid fallbacks
  force both to `1.0`; Wayland prefers premultiplied alpha; internal glass runs
  only under chrome and is disabled by reduced fallback.
- Effects: `[effects]` loads ordered pipelines only when `enabled` and `shaders`
  are non-empty; disabled/empty costs no GPU work. Subset: `textures a b persist`,
  `var <type> <name> <value>`, `startgroup`/`endgroup`, `shaders`,
  `animation_start/stop/step/curve/toggle/duration/reverse/loops`, `attach`,
  `output_texture`. Events: `cursor-trail-move`, `bell`, `focus-in`, `focus-out`,
  `user:<name>`. Shader:
  `fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32>`
  over a prelude with `FxData`/`fx` and `fx_backbuffer/fx_a/fx_b/fx_persist/fx_sampler`;
  `var` replaces typed `const NAME: <type> = ...;` (group wins). User dir is `shader_dir` or
  `$XDG_CONFIG_HOME/corvnox/shaders` / `$HOME/.config/corvnox/shaders`; max 64
  pipelines, 256 KiB per file, regular files only; invalid entries skipped with warnings.
  Built-in `x-trail` ports x-lightning with `BOLT_*`/`SPARK_*` tunables.
- Tabs: `+` button reserves right strip space; close buttons appear when
  `[ui.tabs].show_close_button` and skin `show_close` are on and the slot is wide
  enough; the strip consumes clicks so terminal mouse reporting never sees them.
- Accessibility tree is a pure deterministic model; AT-SPI adapter pending.
  Background PTY output while fully idle waits for the next idle wake (no fd-wait).
## Current Linux scope
Tabs/splits, focus borders, config/theme live reload, `--config`, settings
persistence, clipboard/paste policy, kernel events, built-in/custom skins, image
pipeline, DPI, mouse/wheel, scrollbar, tab buttons/config, GPU compositor with
internal glass and material fallbacks, effects/shaders, zoom, fullscreen,
shortcuts, palette, settings, titlebar modes, opacity, font engine/bitmap fallback
and accessibility model are wired. Pending: real AT-SPI adapter, fd PTY wake,
native macOS/Windows backends, packaging, startup bench, animated images.
