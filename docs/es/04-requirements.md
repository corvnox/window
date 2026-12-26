# window — requisitos

[English](../en/04-requirements.md) | Español

## Requisitos funcionales

Actuales (implementados en Linux):

- FR-W1 Ventana nativa (`ApplicationHandler`) con resize, cierre, teclado,
  commit IME y foco; modos `native`/`custom`/`hidden`, controles/layout por
  skin (semáforos izquierda macOS/iTerm2, glifos derecha kitty/PowerShell),
  drag, doble clic maximizar, minimizar/maximizar/cerrar; DPI escala métricas,
  padding y chrome.
- FR-W2 Tabs y splits con árbol binario; cada pane posee `SessionHost` +
  `UnixBackend`; pump PTY, respuestas/entrada y resize por pane; foco.
- FR-W3 Renderer software con tema presentado por wgpu con sólidos multi-view;
  caché por `ViewId`, subida solo dirty, render paralelo de varios panes sin
  glifos del sistema; swapchain se reconfigura sin fallos.
- FR-W4 Franja de tabs, bordes de foco, ratón/rueda, selección con colores del
  tema, portapapeles copiar/pegar (límite 1 MiB), zoom, fullscreen y atajos.
- FR-W5 Config TOML en `$XDG_CONFIG_HOME/corvnox/window.conf` o
  `$HOME/.config/corvnox/window.conf`; defaults si falta; rangos/colores/enums/
  claves/skins validados; presets y overrides de tema; `[ui] skin` y
  `[ui.modules]`; recarga conserva la última config válida.
- FR-W6 Skins intercambiables: `macos-terminal`, `iterm2`, `kitty`,
  `powershell` con altura/lado/estilo de controles, estilo de tabs, acento,
  entradas de menú y módulos por defecto; cambio desde settings, paleta, menú
  o `Ctrl+Alt+]`/`[`. El chrome usa un canvas RGBA antialias con superficies
  redondeadas, sombras suaves, iconos vectoriales y fuente sans del sistema;
  la barra de menú muestra encabezados por skin con desplegables clicables.
- FR-W7 Módulos acoplables/desacoplables: titlebar, tabs, menú accionable,
  barra de estado y sidebar; alternables desde settings, paleta, menú o
  `Ctrl+Alt+H/T/M/S/B`; el layout reserva solo los módulos acoplados.
- FR-W8 Protocolos locales de imagen: el kernel emite cargas acotadas OSC
  1337/Sixel/Kitty con cursor; `corvnox-graphics` decodifica localmente
  Base64/zlib/PNG/Sixel/Kitty/iTerm2 con cuotas LRU de imágenes/colocaciones;
  `corvnox-render` compone `ImageLayer` RGBA bajo texto/cursor; respuestas de
  consulta Kitty vuelven al PTY; sin crates externos ni red.
- FR-W9 CLI help/version/smoke; `--smoke` verifica ventana + GPU + PTY +
  renderer; Linux implementado; macOS/Windows esqueletos.
- FR-W10 UX: paleta, settings (skins y módulos), temas, opacidad best-effort,
  motor de fuentes con fallback bitmap, modelo de accesibilidad.

## Requisitos no funcionales

- NFR-W1 Rust 1.100, edición 2024, `#![forbid(unsafe_code)]`, clippy `-D warnings`.
- NFR-W2 Lógica de terminal/protocolos fuera de `window`; deps por APIs
  públicas (`session`, `kernel`, `render`, `graphics`, `skins`, `fonts`).
- NFR-W3 Recursos GPU seguros; sin pánicos por entrada; colas/backpressure de
  `session`; cuotas de `graphics`.
- NFR-W4 Docs bilingües EN/ES, cabeceras SPDX, layout RFMT.

## Límites y seguridad

- La rejilla se deriva de píxeles/métricas; fallback `cell_width`/`cell_height`
  (8x16, zoom 12x24/16x32, DPI) o métricas del sistema; acotada a >=1 y
  `u16::MAX`; resize PTY usa la rejilla acotada.
- La salida de terminal es no confiable; `window` nunca ejecuta efectos OSC,
  enlaces ni archivos. Las imágenes quedan acotadas por límites del parser,
  política del kernel (`max_graphics_bytes` 8 MiB) y cuotas de graphics (64 MiB
  de imágenes, 8192 px, 256 imágenes, 1024 colocaciones, 16 MiB de carga);
  entradas malformadas no entran en pánico.
- Portapapeles solo por acción explícita; copiar lee selección o pantalla;
  pegar limitado a 1 MiB.
- La config valida rangos/claves/colores/enums/skins; al arrancar inválida
  falla; la recarga conserva la última buena y reporta el primer error por
  mensaje. Settings aplica en memoria; escribir a `window.conf` pendiente.
- Transparencia/decoraciones dependen del compositor y son best-effort;
  fallback opaco seguro. Render paralelo limitado a >1 pane dirty sin glifos
  del sistema. Accesibilidad expone modelo puro; adaptador AT-SPI pendiente.
  `unsafe` prohibido en este crate; syscalls del SO en `platform`.

## Cobertura y brechas

- Pruebas: 115 tests unitarios en input, panes, config (skins/módulos), chrome,
  menú, titlebar por skin, selección, overlays/paleta/settings, accesibilidad,
  estado de app, pipeline de gráficos kernel→store→render, helpers GPU y
  portapapeles. `--smoke` reporta `WINDOW_SMOKE_OK frames=2`, verificado con las
  cuatro skins y módulos menú/estado/sidebar.
- Pendiente: adaptador AT-SPI real, persistir settings a `window.conf`,
  fallback software ante device loss, bench de arranque, animación de imágenes,
  flujo de consentimiento para archivos locales, backends reales macOS/Windows
  y cableado de empaquetado.
