# window — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

Desktop GUI host for Corvnox Terminal. `window` owns the OS window/event loop,
GPU compositing/presentation, interchangeable UI skins/modules, effects and host
input routing; it contains no VT parser, terminal screen, PTY syscall or
input-encoding logic.

## Current milestone

Linux desktop host (Wayland first, X11 through winit):

- `winit 0.30` `ApplicationHandler` loop; native, custom or hidden titlebar,
  DPI-scaled cell metrics/padding/chrome, four built-in skins (`macos-terminal`,
  `iterm2`, `kitty`, `powershell`) plus declarative custom skins from
  `$XDG_CONFIG_HOME/corvnox/skins` (or `$HOME/.config/corvnox/skins`): regular
  top-level `*.toml`, sorted, max 64 files of 64 KiB, kitty-default DTO
  `deny_unknown_fields`, `SkinDefinition` validation, invalid/duplicate skipped
  with warnings, unknown names fall back to `kitty`. Chrome is painted on an
  anti-aliased RGBA canvas with the system sans UI font, rounded surfaces,
  shadows and vector icons.
- Attachable/detachable modules: titlebar, tab bar, actionable menu bar, status
  bar and sidebar; toggled from settings, palette, menu bar or `Ctrl+Alt+...`,
  with `[ui.modules]` overrides inheriting skin defaults when unset.
- GPU compositor/presenter split under `src/gpu/{presenter,compositor,material,
  scene,shaders}/`: offscreen premultiplied RGBA sRGB scene cleared with
  `background_opacity`, panes composited via `surface.rgba()` source-over,
  chrome overlay, separable internal glass blur only under translucent chrome,
  present pass with global opacity and premultiplied alpha mode on Wayland.
  Window materials resolve and apply through `corvnox-platform::window_material`
  (hints/fallback, no failure on unsupported effects); Linux/Windows/macOS host
  adapters live in `src/hosts/`.
- Config `[ui.window]` (`background`, `opacity`, `blur`, `transparent_cells`,
  `transparency.{respect_reduced_transparency,fallback,prefer}`),
  `[ui.rendering]` (`prefer_font` default false; `box_drawing`, `block_elements`,
  `braille` default true control geometric sprites) and `[ui.tabs]`
  (`show_new_button`, `show_close_button`) plus top-level `opacity`
  (0.2..=1.0 global multiplier). Wayland compositor blur (Hyprland/KWin) is
  compositor-owned; Windows uses the DWM backdrop adapter; macOS vibrancy is
  pending and falls back to solid honestly.
- Effects under `src/effects/`: bounded kitty-compatible `.pipeline` subset
  (`textures`, `var`, groups, shader lists, animation directives, `attach`,
  `output_texture`), external shader directory plus embedded `x-trail`
  (x-lightning port with `BOLT_*`/`SPARK_*` tunables), WGSL `effect_main` over
  the `FxData`/`fx` prelude; zero GPU cost when disabled or `shaders = []`.
- Tab strip buttons: `+` new-tab button and per-tab close button with skin/theme
  style, geometry/hit-test in `src/ui/tabs.rs`, clicks in
  `src/app/state/tab_buttons.rs`; configurable via `[ui.tabs]`.
- Local image pipeline: bounded OSC 1337/Sixel/Kitty events decoded by
  `corvnox-graphics`, composited under glyphs via `corvnox-render` `ImageLayer`;
  Kitty replies routed back to the PTY.
- TOML config at `$XDG_CONFIG_HOME/corvnox/window.conf`,
  `$HOME/.config/corvnox/window.conf` or `--config <path>`; defaults when
  missing; invalid keys/values/colors/enums/skin ids rejected; live reload every
  ~500 ms keeps the last good config; settings commits persist atomically;
  `[clipboard]` denies OSC 52 read/write by default.
- Software renderer with local `fonts` engine (explicit path, family match,
  discovery, Nerd/CJK fallback) and bitmap fallback; `[ui.rendering]` toggles
  (`prefer_font` and sprite ranges) feed `corvnox-render` `RenderOptions`; parallel dirty-pane rendering without
  system glyphs; tabs/splits, selection, clipboard policy, paste protection,
  zoom, fullscreen, palette, settings, theme presets/overrides, kernel
  `CoreEvent` metadata, adaptive event-loop pacing and accessibility model.
- `--smoke` proves window + GPU + PTY + renderer (`WINDOW_SMOKE_OK frames=2`).
- macOS/Windows hosts remain skeletons (`src/hosts/{macos,windows}.rs`,
  `packaging/`); Windows DWM materials are wired through `platform`. Pending:
  real macOS/Windows backends, real AT-SPI adapter, fd-based idle PTY wake,
  packaging wiring, startup bench and animated images.

## Documentation map

1. [Specification](01-specification.md) — modules, contracts, rendering/input flow.
2. [Build](02-build.md) — toolchain, deps, commands, CI, tests.
3. [Usage](03-usage.md) — run, config, effects/shaders, shortcuts, smoke.
4. [Requirements](04-requirements.md) — requirements, limits, coverage, gaps.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0`; snippets inherit `GPL-3.0-or-later`.
