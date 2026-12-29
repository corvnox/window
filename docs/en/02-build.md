# window — build

English | [Español](../es/02-build.md)

## Toolchain and manifest

- `rust-toolchain.toml` pins `1.100.0` with `rustfmt` and `clippy`.
- Edition 2024, MSRV `rust-version = "1.100"`, license `GPL-3.0-or-later`,
  package `window` (no org prefix), binary `window`.
- `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, clippy `all` at warn; CI
  denies warnings.

## Dependencies

- `winit 0.30.13` (rwh_06), `wgpu 31.0.1`, `pollster 0.4`, `arboard 3`
  (clipboard), `serde 1`, `toml 1` (config).
- Local staging crates: `corvnox-session`, `corvnox-platform`,
  `corvnox-input`, `corvnox-render`, `corvnox-graphics`, `corvnox-skins`,
  `fonts`, `corvnox-kernel`, `corvnox-types`.
- `corvnox-graphics` and `corvnox-skins` have zero external crates; image
  decoding (PNG/zlib/base64/Sixel/Kitty/iTerm2) is local. Window materials come
  from `corvnox-platform::window_material`; effect shaders are WGSL compiled by
  `wgpu` at runtime.
- `[patch]` maps git `corvnox/kernel` and `corvnox/libs` dependencies to local
  sibling checkouts for offline staging; `Cargo.lock` is committed.
- Linux (Wayland first, X11 through winit) is implemented, including the GPU
  compositor/presenter, effects and material dispatch. Windows DWM materials are
  wired through `cfg(windows)`; the macOS material adapter reports solid
  fallback; macOS/Windows host skeletons live in `src/hosts/{macos,windows}.rs`
  with packaging under `packaging/`.

## Commands

From `/home/x/github/corvnox/window`:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
cargo run --release
```

Smoke check (Wayland example, expected `WINDOW_SMOKE_OK frames=2`):

```sh
WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke
```

`--smoke` needs a working Wayland or X11 display, spawns
`/bin/sh -c "printf 'window-smoke\n'; sleep 2"`, waits for output, renders at
least two frames and exits 0 (10-second timeout). Normal runs spawn `$SHELL`
(fallback `/bin/sh`).

## CI

`.github/workflows/ci.yml` runs on pushes to `main`/`dev` and PRs:
`ubuntu-latest`, read-only contents, pinned checkout/toolchain actions, then
fmt, clippy and `cargo test`. The display-dependent smoke run is executed on
the developer host; CI keeps headless unit tests.

## Tests

- Unit tests cover input (`keys`, `keymap`, `shortcuts`, `mouse`), panes
  (`layout`, `splits`, `focus`, `zoom`), CLI, config (built-in/custom skin ids,
  custom skin DTO defaults/validation/styles, bounded sorted loader with
  warnings/symlink/oversize/cap skips, registry duplicate policy and kitty
  fallback, module overrides, presets, titlebar, font family/path, opacity, new
  `[ui.window]`/`[ui.rendering]`/`[ui.tabs]`/`[effects]` defaults, parsing,
  ranges and name bounds, `[clipboard]`, atomic persistence roundtrip/failures).
- UI tests cover `chrome/{geometry,tests}` with registry-resolved custom
  geometry, `menu`, skin `titlebar`, `tabs` geometry (new-tab reservation, close
  thresholds, hit order), `text`, `selection`, `screen_source`, `highlight`,
  `theme`, `overlay`/`paste_confirm`, `palette`, `settings` registry skin
  cycling/modules, `canvas`/system-UI text, dropdowns and `accessibility`.
- App-state tests cover selection routing/copy text, paint ids, parallel-render
  predicate, overlay input, config application (including rendering options and
  material/glass/opacity), kernel `CoreEvent` sanitization/policy/progress/shell
  marks/hyperlinks, paste modal painting, graphics events through store into
  rendered pixels, cursor-trail tracker/effect frame/deadline/user events, tab
  button close/activation math, and accessibility snapshots.
- GPU tests cover view cache/alpha-mode helpers, compositor/presenter helpers,
  material request/glass/transparency/opacity policy and material log
  deduplication; effects tests cover `.pipeline` parsing/limits/curves, typed
  `var` parsing/substitution, WGSL prelude layout, scheduler events/loops/reverse,
  loader precedence/bounds/`x-trail` built-in and runtime frame/chain layouts.
- `clipboard` tests cover OSC 52 base64/caps/UTF-8/control policy and paste risk
  detection/cap. Persistence/paste tests use temp paths and never touch the real
  home directory.
- `--smoke` exercises window creation, wgpu adapter/device/surface, shell PTY,
  themed software renderer, pane/chrome multi-view compositing and presentation;
  expected output: `WINDOW_SMOKE_OK frames=2`. Local `fonts`, `render`,
  `graphics`, `skins`, `session` and `platform` crates have their own suites.
