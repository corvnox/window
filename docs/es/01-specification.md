# window — especificación

[English](../en/01-specification.md) | Español

## Diseño RFMT

- `src/lib.rs` — solo cableado y re-exports; `#![forbid(unsafe_code)]`.
- `src/app/{mod.rs,state/{mod.rs,input.rs,render.rs,paint.rs,paste_paint.rs,config.rs,events.rs,graphics.rs,a11y.rs,ids.rs,skin.rs}}`
  — `ApplicationHandler` de winit, arranque, eventos, enrutado de menú/titlebar/
  overlays, composición de frames, registro de skins/definición activa/ciclado,
  aplicación de config, manejo de `CoreEvent` del kernel, pintura del modal de
  pegado, pump de gráficos por pane y snapshots de accesibilidad.
- `src/config/{mod.rs,ui.rs,theme.rs,clipboard.rs,persist.rs,reload.rs,skin/{mod.rs,dto.rs,load.rs,resolve.rs}}`
  — carga/validación TOML, `[ui] skin`/`[ui.modules]`,
  fuente/UI/titlebar/tema, política `[clipboard]` (ambos switches `false` por
  defecto), persistencia atómica de settings, recarga por polling (~500 ms),
  DTO TOML de skin propia (defaults kitty, `deny_unknown_fields`, estilos vía
  `corvnox_skins`), cargador acotado/ordenado y resolución con fallback a kitty.
- `src/clipboard/{mod.rs,system.rs,osc52.rs,paste.rs}` — portapapeles perezoso
  con límite de 1 MiB, decodificación base64/estricta/acotada y política OSC 52,
  y clasificación de riesgo de pegado (CR/LF, controles, tope directo 256 KiB).
- `src/gpu/{mod.rs,presenter.rs,shader.wgsl}` — instancia/superficie/device
  wgpu, pipeline de blit, caché por `ViewId`, subida dirty y alpha/opacidad.
- `src/fonts_bridge.rs` — adaptador del motor local `fonts` con fallback bitmap.
- `src/input/{mod.rs,keymap.rs,shortcuts.rs,mouse.rs,actions.rs,keys.rs}` —
  mapeo winit → `corvnox_input`, atajos, teclas de overlay y acciones.
- `src/panes/{layout,splits,focus,zoom,mod}.rs` — árbol de splits, foco y zoom.
- `src/ui/{chrome/{mod,geometry}.rs,menu,tabs,titlebar,selection,highlight,text,theme,overlay,palette,paste_confirm,settings,accessibility,screen_source,mod}.rs`
  — `ChromeGeometry` clonable con `SkinDefinition` resuelta, hit-testing de
  titlebar según skin, encabezados/entradas de menú del registro, franja de
  tabs, selección, tema, paleta, settings, confirmación de pegado, overlay y
  accesibilidad.
- `src/session_bridge.rs`, `src/cli.rs`, `src/error.rs`, `src/main.rs`,
  `src/hosts/` — puente de sesión (incluye respuestas de protocolo), CLI
  (`--config <path>`, `--smoke`, help/version), errores y hosts (Linux
  implementado; macOS/Windows esqueletos).

## Flujo de ejecución

1. `run`: resuelve `--config` o la ruta por defecto, carga la config, inicia el
   reloader de polling correspondiente, crea event loop y ventana; la ruta se
   guarda en `AppState` para persistir settings.
2. `resumed`: crea ventana (decoración nativa solo en modo `native`), deriva
   métricas/glifos y layout de chrome por skin/módulos, lanza la sesión PTY,
   crea el presentador wgpu y un `GraphicsStore` por pane.
3. Eventos: overlays consumen teclas primero (confirmación de pegado: Enter/`y`
   confirma, Esc/`n` cancela); atajos → acciones; clics de menú mapean
   `MenuCommand` → `Action`; titlebar/menú se consumen antes de la entrada al
   terminal; `Ime::Commit`/`Focused` van al PTY; `Resized` reconfigura
   swapchain, rejillas y tamaño de celda de gráficos.
4. `about_to_wait`: pump acotado por pane; drena eventos del kernel, enruta
   gráficos/scroll al `GraphicsStore`, maneja metadatos de título/cwd/campana/
   OSC 52/notificación/progreso/marca de shell/hipervínculo, escribe respuestas
   al PTY y marca panes dirty; cada ~500 ms aplica config válida en vivo o
   reporta el primer error conservando la última buena. El control flow usa
   deadline de ~8 ms solo dentro de 250 ms de actividad PTY/entrada; si no, el
   deadline de recarga; entrada/redibujado despiertan de inmediato.
5. `RedrawRequested`: construye `ImageLayer` por pane, renderiza panes dirty con
   composición de imágenes, pinta chrome de menú/titlebar/tabs/sidebar/estado
   (con cwd/progreso/campana/nota) y overlays, y presenta vistas cacheadas.

## Contratos y límites

- Sin protocolo de terminal ni pantalla aquí; `session`/`kernel` los poseen.
  El kernel solo reenvía cargas acotadas; la decodificación vive en
  `corvnox-graphics`; perfiles/geometría de UI en `corvnox-skins`.
- Sin `unsafe` en este crate; winit/wgpu encapsulan la plataforma.
- La entrada solo se codifica con `corvnox-input` vía `session`.
- Las escrituras OSC 52 se deniegan por defecto; el opt-in acepta solo `c`/`p`,
  decodifica base64 estricto con límite de 1 MiB, rechaza UTF-8 inválido y
  elimina controles/bidi. Las lecturas nunca filtran texto: sin respuesta por
  defecto, o selección vacía explícita con `osc52_read = true`.
- La protección de pegado corre antes del PTY sea cual sea el bracketed paste:
  CR/LF, controles o más de 256 KiB requieren confirmación; texto imprimible de
  una línea se pega directo; clic derecho abre Copy/Paste/Select screen (o pega directo con `right_click_paste`) y `copy_on_select` copia al soltar. Los hipervínculos se validan (http/https/mailto) y
  se guardan acotados sin apertura automática.
- Títulos/etiquetas/notificaciones/cwd/hipervínculos se sanean y acotan en el
  host; la campana pide atención; las notificaciones quedan en estado/a11y,
  nunca en chrome del sistema.
- La config rechaza claves desconocidas, rangos/colores/enums e ids de skin
  inválidos; la recarga conserva la última válida. Confirmar settings valida,
  serializa y escribe atómicamente (temporal hermano + rename, directorios
  padre, 0600 en Unix) solo con ruta activa; si falla conserva el último archivo
  bueno. Los atajos de ciclado quedan solo en memoria.
- El árbol de accesibilidad es un modelo puro; adaptador AT-SPI pendiente.
  La salida PTY en segundo plano estando inactivo espera el siguiente wake
  porque el loop winit actual no integra fd-wait.

## Alcance Linux actual

Tabs, splits, bordes de foco, config/tema TOML con recarga, `--config` y
persistencia de settings, política de portapapeles, protección de pegado,
eventos del kernel, skins incorporadas/propias cargadas de disco, pipeline de
imágenes, DPI, portapapeles, ratón/rueda, zoom, fullscreen, atajos, paleta,
settings, modos de titlebar, opacidad best-effort, motor de fuentes local
(fallback bitmap) y modelo de accesibilidad están conectados. Pendiente:
adaptador AT-SPI real, wake PTY por fd en reposo, backends macOS/Windows,
empaquetado, animación y bench de arranque.
