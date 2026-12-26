# window — especificación

[English](../en/01-specification.md) | Español

## Diseño RFMT

- `src/lib.rs` — solo cableado y re-exports; `#![forbid(unsafe_code)]`.
- `src/app/{mod.rs,state/{mod.rs,input.rs,render.rs,paint.rs,config.rs,graphics.rs,a11y.rs,ids.rs}}`
  — `ApplicationHandler` de winit, arranque, eventos, enrutado de menú/titlebar/
  overlays, composición de frames, aplicación de skin/módulos, pump del store
  de gráficos por pane y snapshots de accesibilidad.
- `src/config/{mod.rs,ui.rs,theme.rs,reload.rs}` — carga/validación TOML,
  esquema de skin y módulos (`[ui] skin`, `[ui.modules]`), fuente/UI/titlebar,
  presets/overrides de tema y recarga por polling (~500 ms) conservando la
  última config buena.
- `src/gpu/{mod.rs,presenter.rs,shader.wgsl}` — instancia/superficie/device
  wgpu, pipeline de blit, caché por `ViewId`, subida dirty y alpha/opacidad.
- `src/fonts_bridge.rs` — adaptador del motor local `fonts` con fallback bitmap.
- `src/input/{mod.rs,keymap.rs,shortcuts.rs,mouse.rs,actions.rs,keys.rs}` —
  mapeo winit → `corvnox_input`, atajos (incluye skins/módulos `Ctrl+Alt+...`),
  teclas de overlay y acciones; testeado.
- `src/panes/{layout,splits,focus,zoom,mod}.rs` — árbol de splits, foco y zoom.
- `src/ui/{chrome,menu,tabs,titlebar,selection,highlight,text,theme,overlay,palette,settings,accessibility,screen_source,mod}.rs`
  — geometría pura de chrome (menú/titlebar/tabs/estado/sidebar), hit-testing
  de titlebar según skin, layout de menú, franja de tabs, selección, tema,
  paleta, settings (skin + módulos), overlay y modelo de accesibilidad.
- `src/session_bridge.rs`, `src/clipboard.rs`, `src/cli.rs`, `src/error.rs`,
  `src/main.rs`, `src/hosts/` — puente de sesión (incluye respuestas de
  protocolo), portapapeles, CLI/errores y hosts (Linux implementado;
  macOS/Windows esqueletos).

## Flujo de ejecución

1. `run`: carga config, inicia recarga por polling, crea event loop y ventana.
2. `resumed`: crea ventana (decoración nativa solo en modo `native`), deriva
   métricas/glifos y layout de chrome por skin/módulos, lanza la sesión PTY,
   crea el presentador wgpu y un `GraphicsStore` por pane.
3. Eventos: overlays consumen teclas primero; atajos → acciones; clics de menú
   mapean `MenuCommand` → `Action`; titlebar/menú se consumen antes de la
   entrada al terminal; `Ime::Commit`/`Focused` van al PTY; `Resized`
   reconfigura swapchain, rejillas y tamaño de celda de gráficos.
4. `about_to_wait`: pump acotado por pane; drena eventos del kernel por pane,
   enruta `CoreEvent::Graphics` al `GraphicsStore` del pane, escribe respuestas
   de protocolo al PTY y marca panes dirty; cada ~500 ms aplica config válida
   en vivo (skins, módulos, tema, fuentes, chrome, título, opacidad) o reporta
   el primer error y conserva la última config buena.
5. `RedrawRequested`: construye `ImageLayer` por pane desde las colocaciones,
   renderiza panes dirty con composición de imágenes (texto/cursor encima),
   pinta chrome de menú/titlebar/tabs/sidebar/estado y overlays, y presenta las
   vistas cacheadas por `ViewId`.

## Contratos y límites

- Sin protocolo de terminal ni pantalla aquí; `session`/`kernel` los poseen.
  El kernel solo reenvía cargas gráficas crudas acotadas; la decodificación
  vive en `corvnox-graphics`; perfiles/geometría de UI en `corvnox-skins`.
- Sin `unsafe` en este crate; winit/wgpu encapsulan la plataforma.
- La entrada solo se codifica con `corvnox-input` vía `session`.
- La config rechaza claves desconocidas, rangos/colores/enums/skins inválidos;
  la recarga conserva la última config válida.
- El árbol de accesibilidad es un modelo puro; adaptador AT-SPI pendiente.
  Settings aplica en memoria; persistir a `window.conf` está pendiente.
- Transparencia/opacidad y decoraciones dependen del compositor, best-effort.

## Alcance Linux actual

Tabs, splits, bordes de foco, config/tema TOML con recarga, skins y módulos de
UI, pipeline de imágenes, DPI, portapapeles, ratón/rueda, zoom, fullscreen,
atajos, paleta, settings, modos de titlebar, opacidad best-effort, motor de
fuentes local (fallback bitmap) y modelo de accesibilidad están conectados.
Pendiente: adaptador AT-SPI real, persistir settings, backends macOS/Windows,
empaquetado, animación y bench de arranque.
