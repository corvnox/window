# window — compilación

[English](../en/02-build.md) | Español

## Toolchain y manifiesto

- `rust-toolchain.toml` fija `1.100.0` con `rustfmt` y `clippy`.
- Edición 2024, MSRV `rust-version = "1.100"`, licencia `GPL-3.0-or-later`,
  paquete `window` (sin prefijo org), binario `window`.
- `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, clippy `all` en warn; CI
  niega warnings.

## Dependencias

- `winit 0.30.13` (rwh_06), `wgpu 31.0.1`, `pollster 0.4`, `arboard 3`
  (portapapeles), `serde 1`, `toml 1` (config).
- Crates locales de staging: `corvnox-session`, `corvnox-platform`,
  `corvnox-input`, `corvnox-render`, `corvnox-graphics`, `corvnox-skins`,
  `fonts`, `corvnox-kernel`, `corvnox-types`.
- `corvnox-graphics` y `corvnox-skins` no tienen crates externos; la
  decodificación de imágenes (PNG/zlib/base64/Sixel/Kitty/iTerm2) es local. Los
  materiales de ventana vienen de `corvnox-platform::window_material`; los
  shaders de efectos son WGSL compilados por `wgpu` en runtime.
- `[patch]` mapea dependencias git `corvnox/kernel` y `corvnox/libs` a checkouts
  hermanos locales para staging offline; `Cargo.lock` está versionado.
- Linux (Wayland primero, X11 vía winit) está implementado, incluidos compositor/
  presentador GPU, efectos y despacho de materiales. Los materiales DWM de
  Windows se conectan vía `cfg(windows)`; el adaptador de materiales macOS reporta
  fallback sólido; los esqueletos de host macOS/Windows viven en
  `src/hosts/{macos,windows}.rs` con empaquetado en `packaging/`.

## Comandos

Desde `/home/x/github/corvnox/window`:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
cargo run --release
```

Smoke check (ejemplo Wayland, esperado `WINDOW_SMOKE_OK frames=2`):

```sh
WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke
```

`--smoke` requiere display Wayland o X11, lanza
`/bin/sh -c "printf 'window-smoke\n'; sleep 2"`, espera salida, renderiza al
menos dos frames y sale con 0 (timeout de 10 segundos). La ejecución normal
lanza `$SHELL` (fallback `/bin/sh`).

## CI

`.github/workflows/ci.yml` corre en pushes a `main`/`dev` y PRs: `ubuntu-latest`,
contents de solo lectura, actions de checkout/toolchain fijadas por SHA, luego
fmt, clippy y `cargo test`. El smoke que necesita display se ejecuta en el host
de desarrollo; CI mantiene tests unitarios headless.

## Pruebas

- Tests unitarios cubren input (`keys`, `keymap`, `shortcuts`, `mouse`), panes
  (`layout`, `splits`, `focus`, `zoom`), CLI, config (ids de skins incorporadas/
  propias, DTO de skin propia con defaults/validación/estilos, cargador acotado y
  ordenado con avisos/symlink/tamaño/cupo, duplicados y fallback kitty, overrides
  de módulos, presets, titlebar, fuente family/path, opacidad, defaults/parseo/
  rangos/límites de nombres nuevos de `[ui.window]`/`[ui.rendering]`/`[ui.tabs]`/
  `[effects]`, `[clipboard]`, roundtrip/fallos de persistencia atómica).
- UI cubre `chrome/{geometry,tests}` con geometría propia resuelta por registro,
  `menu`, `titlebar` por skin, geometría de `tabs` (reserva del botón nuevo,
  umbrales de cierre, orden de hit-test), `text`, `selection`, `screen_source`,
  `highlight`, `theme`, `overlay`/`paste_confirm`, `palette`, `settings` con
  ciclado de skins/módulos, `canvas`/texto del sistema, desplegables y
  `accessibility`.
- Estado de app cubre selección/copia, ids de pintura, render paralelo, overlays,
  aplicación de config (incluidas opciones de render y material/glass/opacidad),
  saneo/política/progreso/marcas de shell/enlaces de `CoreEvent`, pintura del
  modal de pegado, eventos de gráficos → store → píxeles, tracker de cursor
  trail/frame/deadline/eventos de usuario, matemática de cierre/activación de
  botones de tabs y snapshots de accesibilidad.
- GPU cubre helpers de caché de vistas/alpha-mode, helpers de compositor/
  presentador, política de petición/glass/transparencia/opacidad de material y
  deduplicación del log; efectos cubren parseo/límites/curvas de `.pipeline`,
  `var` tipado/sustitución, layout del preludio WGSL, eventos/loops/reverse del
  scheduler, precedencia/cotas del loader/built-in `x-trail` y layouts de runtime
  frame/chain.
- `clipboard` cubre base64/caps/UTF-8/controles OSC 52 y detección/tope de
  pegado. Las pruebas de persistencia/pegado usan rutas temporales y nunca tocan
  el home real.
- `--smoke` ejercita ventana, adapter/device/surface wgpu, PTY con shell,
  renderer software con tema, composición multi-view de panes/chrome y
  presentación; salida esperada: `WINDOW_SMOKE_OK frames=2`. Los crates locales
  `fonts`, `render`, `graphics`, `skins`, `session` y `platform` tienen sus
  propias suites.
