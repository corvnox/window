# window — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

Desktop GUI host for Corvnox Terminal. `window` owns the OS window/event loop,
GPU surface, interchangeable UI skins/modules and host input routing; it
contains no VT parser, terminal screen, PTY syscall or input-encoding logic.

## Current milestone

Linux desktop host (Wayland first, X11 through winit):

- `winit 0.30` `ApplicationHandler` loop; native, custom or hidden titlebar,
  DPI-scaled cell metrics/padding/chrome, and four built-in skins
  (`macos-terminal`, `iterm2`, `kitty`, `powershell`) as the base profiles,
  plus declarative custom skins loaded from `$XDG_CONFIG_HOME/corvnox/skins`
  (or `$HOME/.config/corvnox/skins`): top-level regular `*.toml`, sorted, max
  64 files of 64 KiB, DTO `serde(default, deny_unknown_fields)` inheriting
  kitty, `SkinDefinition` validation, invalid/duplicate skipped with warnings,
  unknown runtime names fall back to `kitty` with a warning. Chrome is painted
  on an anti-aliased RGBA canvas with the system sans UI font
  (`fonts::FontEngine::system_ui`), rounded surfaces, shadows and vector icons.
- Attachable/detachable UI modules: titlebar, tab bar, actionable menu bar,
  bottom status bar and left sidebar; toggled from settings, command palette,
  menu bar or `Ctrl+Alt+...` shortcuts, with explicit `[ui.modules]` config
  overrides that inherit skin defaults when unset.
- Local image pipeline: kernel forwards bounded OSC 1337 (iTerm2), Sixel DCS
  and Kitty APC graphics events with cursor position; `corvnox-graphics`
  decodes PNG/zlib/base64 locally with quotas and placements; panes composite
  RGBA images under glyphs via `corvnox-render` `ImageLayer`; Kitty query
  replies are written back to the PTY. No network or external decode crates.
- TOML config at `$XDG_CONFIG_HOME/corvnox/window.conf`,
  `$HOME/.config/corvnox/window.conf` or `--config <path>`; defaults when
  missing; invalid values, unknown keys, colors, enums and skin-id syntax
  rejected; custom skin ids and `[font] family`/`path` selection validated.
  `[clipboard]` denies OSC 52 read/write by default; settings commits persist
  atomically to the active path. Live reload polls every ~500 ms and keeps the
  last good config on errors; unknown skin names fall back safely.
- Software renderer with theme background/foreground/cursor presented through
  a `wgpu 31` surface and blit shader; cached per-pane/chrome views and
  dirty-pane uploads; parallel rendering for multiple dirty panes when system
  glyphs are not used. Local `fonts` engine (explicit path, family match,
  system discovery) with bitmap fallback.
- Direct `SessionHost` per pane with real shell; PTY output to kernel, replies,
  keys, IME commits, focus and mouse/wheel to PTY; per-pane resize;
  tabs/splits/layout, selection, clipboard policy, paste protection, zoom,
  fullscreen, command palette, settings modal, theme presets/overrides,
  kernel `CoreEvent` metadata (title/cwd/bell/OSC 52/notification/progress/
  shell marks/hyperlinks), adaptive event-loop pacing and accessibility model.
- `--smoke` proves window + GPU + PTY + renderer end to end
  (`WINDOW_SMOKE_OK frames=2`); verified with every skin plus menu/status/
  sidebar modules.
- macOS/Windows remain skeletons (`src/hosts/{macos,windows}.rs`, `packaging/`).
  Pending: real AT-SPI adapter, fd-based idle PTY wake, real macOS/Windows
  backends, packaging wiring, startup bench and animated images.

## Documentation map

1. [Specification](01-specification.md) — modules, contracts, rendering/input flow.
2. [Build](02-build.md) — toolchain, deps, commands, CI, tests.
3. [Usage](03-usage.md) — run, config, shortcuts, smoke, troubleshooting.
4. [Requirements](04-requirements.md) — requirements, limits, coverage, gaps.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0`; snippets inherit `GPL-3.0-or-later`.
