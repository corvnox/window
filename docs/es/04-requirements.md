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
  claves y sintaxis de skin-id (`[a-z0-9_-]`, 1..=64, extremos alfanuméricos)
  validados; `[ui] skin` string acepta incorporadas o ids propios; presets y
  overrides de tema; `[ui.modules]`; `[font] family` y `path` validados
  imprimibles/acotados; recarga conserva la última config válida.
- FR-W6 Skins intercambiables: `macos-terminal`, `iterm2`, `kitty`,
  `powershell` siguen siendo la base con altura/lado/estilo de controles,
  estilo de tabs, acento, entradas de menú y módulos por defecto propios. Las
  skins propias declarativas se cargan de `$XDG_CONFIG_HOME/corvnox/skins` (o
  `$HOME/.config/corvnox/skins`): solo `*.toml` regulares de nivel superior,
  ordenados, máximo 64 archivos de 64 KiB, DTO con defaults kitty y
  `deny_unknown_fields`, estilos vía `FromStr` de `corvnox_skins`,
  `SkinDefinition::validate`; las incorporadas se registran primero, duplicados
  rechazados, inválidos/duplicados omitidos con avisos. Settings, paleta, menú
  o `Ctrl+Alt+]`/`[` recorren el orden del registro (incorporadas y propias);
  nombres desconocidos avisan y caen a `kitty`. El chrome usa un canvas RGBA
  antialias con superficies redondeadas, sombras, iconos vectoriales y fuente
  sans del sistema; el menú empareja encabezados con grupos incorporados y
  resuelve entradas por el registro.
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
- FR-W10 UX: paleta, settings (ciclado de skins del registro y módulos),
  temas, opacidad best-effort, motor de fuentes que elige `path` explícito,
  luego `family`, luego descubrimiento con fallback bitmap, y modelo de
  accesibilidad con geometría de chrome clonada.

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
- La config valida rangos/claves/colores/enums/sintaxis de skin-id; al
  arrancar inválida falla; la recarga conserva la última buena y reporta el
  primer error por mensaje. Las skins propias son entrada hostil: escaneo
  acotado (64 archivos, 64 KiB, regulares de nivel superior, sin recursión/
  symlinks), `deny_unknown_fields`, defaults kitty, análisis de estilos y
  `SkinDefinition::validate` rechazan controles/texto excesivo/geometría
  inválida; los avisos de omisión nunca entran en pánico; nombres
  desconocidos en runtime caen a `kitty` con aviso. Settings aplica en memoria;
  escribir a `window.conf` pendiente.
- Transparencia/decoraciones dependen del compositor y son best-effort;
  fallback opaco seguro. Render paralelo limitado a >1 pane dirty sin glifos
  del sistema. Accesibilidad expone modelo puro; adaptador AT-SPI pendiente.
  `unsafe` prohibido en este crate; syscalls del SO en `platform`.

## Cobertura y brechas

- Pruebas: 134 tests unitarios en input, panes, config (DTO/cargador/validación/fallback de skins propias, skins/módulos, fuentes), chrome/menú/titlebar,
  selección, overlays/paleta/settings con ciclado de skins, accesibilidad, estado de app, pipeline de gráficos, GPU y portapapeles.
  `--smoke` reporta `WINDOW_SMOKE_OK frames=2` con las cuatro incorporadas y módulos menú/estado/sidebar.
- Pendiente: adaptador AT-SPI real, persistir settings a `window.conf`,
  fallback software ante device loss, bench de arranque, animación de imágenes,
  flujo de consentimiento para archivos locales, backends reales macOS/Windows
  y cableado de empaquetado.
