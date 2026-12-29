# window — requisitos
[English](../en/04-requirements.md) | Español
## Requisitos funcionales
Actuales (implementados en Linux):
- FR-W1 Ventana nativa (`ApplicationHandler`) con resize, cierre, teclado, commit IME y foco;
  modos `native`/`custom`/`hidden`, controles/layout por skin, drag, doble clic maximizar,
  minimizar/maximizar/cerrar; DPI escala métricas, padding y chrome.
- FR-W2 Tabs y splits con árbol binario; cada pane posee `SessionHost` + `UnixBackend`; pump PTY, respuestas/entrada y resize por pane; foco y bordes de foco.
- FR-W3 Ruta GPU en `src/gpu/{presenter,compositor,material,scene,shaders}/`: escena offscreen
  RGBA sRGB premultiplicada limpiada con `background_opacity`, panes vía `surface.rgba()`
  source-over, overlay de chrome, glass/blur interno separable solo bajo chrome translúcido,
  efectos entre escena y present; texturas/bind groups por `ViewId`, subidas dirty, render
  paralelo de >1 pane dirty sin glifos del sistema; present aplica opacidad global y alpha
  premultiplicado en Wayland (fallback opaco); materiales vía `corvnox-platform::window_material`
  con pistas/fallback y sin fallar el arranque.
- FR-W4 Franja con botón `+` y cierre por tab (geometría/hit-test en `src/ui/tabs.rs`, clics en
  `src/app/state/tab_buttons.rs`: `+` crea, cierre cierra esa tab o sale en la última, un slot
  activa; la tira consume clics); ratón/rueda, selección con colores del tema, portapapeles
  copiar/pegar (1 MiB) con confirmación de pegado inseguro, zoom, fullscreen y atajos;
  `CoreEvent`s del kernel actualizan estado acotado.
- FR-W5 Config TOML en `$XDG_CONFIG_HOME/corvnox/window.conf`,
  `$HOME/.config/corvnox/window.conf` o `--config <path>`; defaults si falta; rangos/colores/
  enums/claves/skin-id validados; `[ui.window]` (`background = solid|transparent|blur|acrylic|
  mica|vibrancy`, `opacity` 0.0..=1.0 capa de fondo, `blur`, `transparent_cells`),
  `[ui.window.transparency]` (`respect_reduced_transparency`, `fallback = solid|dim|none`,
  `prefer`), `[ui.rendering]` (`prefer_font` false por defecto,
  `box_drawing`/`block_elements`/`braille` true por defecto sprites geométricos), `[ui.tabs]`
  (`show_new_button`, `show_close_button`), `[effects]` (`enabled`, `shaders` máx 16 nombres
  1..=64 chars, `shader_dir`, `allow_user_shaders`, `animation_step_ms` 1..=1000), `opacity`
  superior 0.2..=1.0 multiplicador global; recarga conserva la última válida; settings persiste
  atómicamente.
- FR-W6 Skins: incorporadas `macos-terminal`, `iterm2`, `kitty`, `powershell`; propias desde
  `$XDG_CONFIG_HOME/corvnox/skins` (o `$HOME/.config/corvnox/skins`) con escaneo acotado de
  archivos regulares (máx 64 archivos, 64 KiB), DTO `deny_unknown_fields` con defaults kitty,
  parseo de estilos y validación; incorporadas primero, duplicados rechazados, inválidos
  omitidos con avisos, desconocidos caen a `kitty`; chrome en canvas RGBA antialias con
  superficies redondeadas, sombras, iconos vectoriales y fuente sans del sistema.
- FR-W7 Módulos acoplables/desacoplables: titlebar, tabs, menú accionable, estado y sidebar; alternables desde settings, paleta, menú o `Ctrl+Alt+H/T/M/S/B`; reserva solo los acoplados.
- FR-W8 Protocolos locales de imagen: el kernel emite cargas acotadas OSC 1337/Sixel/Kitty con
  cursor; `corvnox-graphics` decodifica localmente con cuotas LRU; `corvnox-render` compone
  `ImageLayer` RGBA bajo texto/cursor; respuestas Kitty vuelven al PTY; sin crates externos ni red.
- FR-W9 CLI help/version/smoke y `--config <path>`; `--smoke` verifica ventana + GPU + PTY +
  renderer; despacho de materiales en `src/hosts/{mod,linux,windows,macos}.rs`; macOS/Windows
  siguen esqueletos.
- FR-W10 UX: paleta, settings, temas, opacidad, motor de fuentes (`path` -> `family` ->
  descubrimiento) con fallback bitmap alimentando `RenderOptions` desde `[ui.rendering]`
  (incluido `prefer_font`), modelo de accesibilidad y política de material/glass/opacidad recargable en vivo.
- FR-W11 Política de materiales: `[ui.window]` mapea a `MaterialRequest` (`prefer` -> fondo/
  `blur` -> transparencia reducida -> capacidad -> fallback). Linux es sonda pura de entorno:
  Hyprland/KWin blur del compositor con pista, GNOME/Sway/Wayland/X11 solo transparencia,
  entorno vacío sólido, `reduced_transparency = false`, sin editar reglas; Windows DWM
  (`cfg(windows)`); vibrancy macOS pendiente con fallback sólido honesto; diagnóstico único al
  cambiar.
- FR-W12 Efectos: subconjunto `.pipeline` acotado compatible kitty (`textures a b persist`,
  `var`, grupos, `shaders`, directivas de animación, `attach`, `output_texture`), eventos
  `cursor-trail-move`/`bell`/`focus-in`/`focus-out`/`user:<name>`, WGSL `effect_main` sobre el
  preludio `FxData`/`fx` (`fx_backbuffer/fx_a/fx_b/fx_persist/fx_sampler`), sustitución de
  `var` sobre `const NAME: <type> = ...;` (grupo gana), directorio `shader_dir` o XDG/HOME
  `corvnox/shaders`, `x-trail` embebido (porte x-lightning con `BOLT_*`/`SPARK_*`), inválidos
  omitidos con avisos, coste GPU cero con `enabled = false` o `shaders = []`; estado/eventos/
  deadline del cursor trail en `src/app/state/effects.rs`.
## Requisitos no funcionales
- NFR-W1 Rust 1.100, edición 2024, `#![forbid(unsafe_code)]`, clippy `-D warnings`.
- NFR-W2 Lógica de terminal/protocolos fuera de `window`; deps por APIs públicas (`session`,
  `platform`, `kernel`, `render`, `graphics`, `skins`, `fonts`).
- NFR-W3 Recursos GPU seguros; sin pánicos por entrada; colas/backpressure de `session`; cuotas
  de `graphics`; trabajo de effects/glass omitido si está inactivo.
- NFR-W4 Docs bilingües EN/ES, cabeceras SPDX, layout RFMT.
## Límites y seguridad
- La rejilla se deriva de píxeles/métricas (8x16, zoom 12x24/16x32, DPI) o métricas del
  sistema; acotada a >=1 y `u16::MAX`; resize PTY usa la rejilla acotada por pane.
- La salida de terminal es no confiable; `window` nunca ejecuta efectos OSC, enlaces ni
  archivos. Las imágenes quedan acotadas por límites del parser, política del kernel
  (`max_graphics_bytes` 8 MiB) y cuotas de graphics; entradas malformadas no entran en pánico.
- Copiar/pegar es explícito; pegar limitado a 1 MiB y protegido antes del PTY sea cual sea el
  bracketed paste. OSC 52 escritura/lectura deniegan por defecto; escritura opt-in solo `c`/`p`,
  base64 estricto ≤1 MiB decodificado, UTF-8 válido, controles/bidi eliminados; lectura opt-in
  responde vacío y nunca filtra texto.
- Skins y shaders son entrada hostil: skins usan escaneo acotado (64 archivos, 64 KiB, regulares
  de nivel superior, sin recursión/symlinks), `deny_unknown_fields` y validación; shaders/
  pipelines solo archivos regulares (sin symlinks), máx 64 pipelines y 256 KiB por archivo más
  límites del parser (16 grupos, 8 shaders/grupo, 64 vars/ámbito, 256 totales, líneas 4096
  bytes, números finitos, duraciones ≤24 h); inválidos se omiten con avisos y nunca entran en
  pánico. Settings escribe atómicamente temporal+rename (directorios padre, 0600 Unix) y
  conserva el último archivo bueno al fallar.
- Los materiales nunca fallan el arranque: fallback sólido opaco seguro, Linux nunca edita
  reglas del compositor, blur/pistas Wayland son del compositor, fallos DWM de Windows caen a
  sólido. El glass interno solo corre bajo chrome y se desactiva en superficies opacas o
  fallback reducido.
- Render paralelo limitado a >1 pane dirty sin glifos del sistema. Accesibilidad expone modelo
  puro; adaptador AT-SPI pendiente. `unsafe` prohibido en este crate; syscalls/FFI en
  `platform`/winit/wgpu.
## Cobertura y brechas
- Pruebas: unitarios en CLI, protección de pegado, eventos del kernel, config (skins/módulos/
  fuentes/`[ui.window]`/`[ui.rendering]`/`[ui.tabs]`/`[effects]`/`[clipboard]`/persistencia),
  chrome/menú/titlebar/botones de tabs, modal, overlays/paleta/settings, accesibilidad, estado
  de app (cursor trail, botones), gráficos, helpers GPU/material, parser/loader/scheduler/
  runtime de efectos y política OSC 52; `--smoke` reporta `WINDOW_SMOKE_OK frames=2`.
- Pendiente: adaptador AT-SPI real, wake PTY por fd, fallback software ante device loss, bench de arranque, imágenes animadas, consentimiento local, backends reales macOS/Windows, vibrancy, empaquetado.
