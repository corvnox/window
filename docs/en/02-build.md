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
  decoding (PNG/zlib/base64/Sixel/Kitty/iTerm2) is local.
- `[patch]` maps git `corvnox/kernel` and `corvnox/libs` dependencies to local
  sibling checkouts for offline staging; `Cargo.lock` is committed.
- Linux (Wayland first, X11 through winit) is implemented; macOS/Windows
  hosts are skeletons in `src/hosts/{macos,windows}.rs` with packaging under
  `packaging/`.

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

- 180 unit tests cover input (`keys`, `keymap`, `shortcuts`, `mouse`), panes
  (`layout`, `splits`, `focus`, `zoom`), CLI (`--config`/`--smoke` parsing), `config`
  (built-in/custom skin ids, custom skin TOML DTO defaults/validation/style
  parsing, bounded sorted directory loader with warnings/symlink/oversize/cap
  skips, registry duplicate policy and kitty fallback, module overrides,
  presets, titlebar, font family/path, opacity, `[clipboard]` defaults/validation,
  atomic persistence roundtrip/failure paths), `ui` (`chrome/{geometry,tests}`
  with registry-resolved custom geometry, `menu` skin headings/canonical custom
  entries, skin `titlebar` definitions, `tabs`, `text`, `selection`,
  `screen_source`, `highlight`, `theme`, `overlay`/`paste_confirm` confirm-cancel
  flow, `palette`, `settings` with registry skin cycling/module rows, modern
  `canvas`/system-UI text, dropdowns, `accessibility`), app state (selection
  routing/copy text, paint ids, parallel-render predicate, overlay input,
  config application, kernel `CoreEvent` sanitization/policy/progress/shell
  marks/hyperlinks, paste modal painting, kernel graphics events through store
  into rendered pixels, accessibility snapshot), GPU view cache/alpha-mode
  helpers (`presenter`), `clipboard` (OSC 52 base64/caps/UTF-8/control policy
  and paste risk detection/cap). Persistence/paste tests use temp paths and
  never touch the real home directory.
- `--smoke` exercises window creation, wgpu adapter/device/surface, shell PTY,
  themed software renderer, pane/chrome multi-view presentation; expected
  output: `WINDOW_SMOKE_OK frames=2`. Verified with all four skins and with
  menu bar, status bar, sidebar and custom titlebar attached.
- Local `fonts`, `render`, `graphics`, `skins`, `session` and `platform` crates
  are separate dependencies with their own suites. Custom skin DTO/loader tests
  use temporary directories and never mutate the user's config environment.
