# window — especificación
[English](../en/01-specification.md) | Español
## Diseño RFMT
- `src/lib.rs` — solo cableado y re-exports; `#![forbid(unsafe_code)]`.
- `src/app/{mod.rs,state/{mod.rs,input.rs,render.rs,paint.rs,paste_paint.rs,config.rs,events.rs,graphics.rs,effects.rs,tab_buttons.rs,a11y.rs,ids.rs,skin.rs}}`
  — `ApplicationHandler` de winit, arranque, eventos, enrutado de menú/titlebar/
  overlays, composición de frames, registro de skins/definición/ciclado,
  aplicación de config, `CoreEvent` del kernel, pintura del modal de pegado,
  pump de gráficos, estado/eventos/deadlines del cursor trail, clics de botones
  de tabs y snapshots de accesibilidad.
- `src/config/{mod.rs,ui.rs,theme.rs,clipboard.rs,effects.rs,persist.rs,reload.rs,skin/{mod.rs,dto.rs,load.rs,resolve.rs}}`
  — esquema/validación TOML (`[ui.window]`/`[ui.window.transparency]`,
  `[ui.rendering]`, `[ui.tabs]`, `[effects]`, `[clipboard]`), persistencia atómica y DTO/loader de skins.
- `src/clipboard/{mod.rs,system.rs,osc52.rs,paste.rs}` — portapapeles perezoso
  (límite 1 MiB), base64/estricto/acotado OSC 52 y clasificación de riesgo de pegado.
- `src/gpu/{mod.rs,compositor/{mod,pipeline,blur,target}.rs,presenter/{mod,effects,present_pass,surface}.rs,material/{mod,policy,log}.rs,scene/{mod,cache,frame}.rs,shaders/*.wgsl}`
  — escena offscreen `Rgba8UnormSrgb` premultiplicada, caché/subidas dirty, overlay
  de chrome, blur glass separable, efectos, pase de present, política alpha y material log.
- `src/effects/{mod,error,loader,pipeline,prelude,runtime,scheduler,vars,builtins}`
  — parser/modelo `.pipeline` acotado compatible kitty, `var` tipado, cargador,
  preludio WGSL, cadena GPU de efectos y planificador de animación.
- `src/fonts_bridge.rs` — adaptador local `fonts` con fallback bitmap;
  `src/input/{mod,keymap,shortcuts,mouse,actions,keys}.rs`, `src/panes/` — mapeo
  winit → `corvnox_input`, acciones, splits/foco/zoom.
- `src/ui/{chrome/{mod,geometry}.rs,menu,tabs,titlebar,selection,highlight,text,theme,overlay,palette,paste_confirm,settings,accessibility,screen_source,mod}.rs`
  — `ChromeGeometry`, hit-testing de titlebar, menús, geometría de tabs
  (`TabBarGeometry`, `TabSlotGeometry`, `TabBarHit`), overlays y a11y.
- `src/session_bridge.rs`, `src/cli.rs`, `src/error.rs`, `src/main.rs`, `src/hosts/{mod,linux,windows,macos}.rs`
  — puente de sesión, CLI (`--config`, `--smoke`), errores, hosts y materiales.
## Flujo de ejecución
1. `run`: resuelve `--config`/ruta por defecto, carga config, inicia reloader,
   crea event loop/ventana con la pista de `window_needs_transparency`.
2. `resumed`: crea ventana (decoración nativa solo en modo `native`), aplica el
   material resuelto vía `hosts::apply_window_material`, deriva métricas/glifos/
   chrome, lanza PTY, construye `GpuPresenter` (opacidad de fondo/global, estado
   de material, config de efectos) y `GraphicsStore` por pane.
3. Eventos: overlays consumen teclas primero; atajos → acciones; clics de menú/
   tira de tabs/titlebar se consumen antes de la entrada al terminal. Pulsación
   izquierda en la tira: `+` ejecuta `NewTab`, un icono de cierre cierra esa
   pestaña (la última sale) y un slot la activa. `Ime::Commit`/`Focused` y
   `FocusIn`/`FocusOut`/campana mapean a PTY/materiales/efectos; `Resized`
   reconfigura swapchain, rejillas y efectos.
4. `about_to_wait`: drena eventos del kernel por pane, enruta gráficos/metadatos
   y marca panes dirty; cada ~500 ms aplica config en vivo (skins, módulos, tema,
   fuentes, opciones de render, tabs, `[ui.window]`, `[effects]`) o conserva la
   última buena. Deadline ~8 ms cerca de actividad, si no recarga, más efectos.
5. `RedrawRequested`: renderiza panes dirty, construye canvas de chrome, sube
   `FrameView`s (RGBA de pane + chrome) y compone offscreen: clear = fondo del
   tema premultiplicado por `background_opacity`; panes source-over vía
   `surface.rgba()`; blur glass interno bajo chrome solo si está activo; cadena
   de efectos opcional; present aplica opacidad global y alpha premultiplicado/directo.
## Contratos y límites
- Sin protocolo de terminal ni pantalla aquí; `session`/`kernel` los poseen. El kernel
  reenvía cargas acotadas; decodificación en `corvnox-graphics`; perfiles UI en `corvnox-skins`.
  Sin `unsafe`; entrada solo vía `corvnox-input`/`session`.
- OSC 52 escritura denegada por defecto; opt-in solo `c`/`p`, base64 estricto
  ≤1 MiB, UTF-8, elimina controles/bidi; lectura nunca filtra texto. Protección
  de pegado antes del PTY para CR/LF/controles/>256 KiB; texto imprimible de una
  línea pega directo; se respetan `right_click_paste`/`copy_on_select`; enlaces
  validados y acotados.
- Títulos/cwd/notificaciones/enlaces saneados y acotados; campana pide atención;
  notificaciones quedan en estado/a11y. La config rechaza claves desconocidas,
  rangos, `#rrggbb`, enums e ids; recarga conserva la última válida; settings
  escribe atómicamente temporal+rename (directorios padre, 0600 Unix) y si falla
  conserva el último archivo bueno; atajos de ciclado solo en memoria.
- Materiales: `[ui.window]` mapea a `corvnox_platform::window_material`
  (`background`, `blur`, `transparency.{respect_reduced_transparency,fallback,prefer}`);
  resolución `prefer` -> fondo/`blur` -> transparencia reducida -> capacidad ->
  fallback. Sonda Linux: blur de compositor Hyprland/KWin con pista, otros solo
  transparencia, `reduced_transparency=false`, reglas intactas; Windows adaptador
  DWM; vibrancy macOS pendiente y sólido con motivo; diagnóstico único al cambiar.
- La `opacity` de fondo (0.0..=1.0) limpia la escena; la `opacity` global
  (0.2..=1.0) multiplica en present. Superficies opacas y fallbacks sólidos
  reducidos fuerzan ambas a `1.0`; Wayland prefiere alpha premultiplicado; el
  glass interno solo corre bajo chrome y se desactiva con fallback reducido.
- Efectos: `[effects]` carga pipelines ordenados solo si `enabled` y `shaders` no
  están vacíos; desactivado/vacío no gasta GPU. Subconjunto: `textures a b
  persist`, `var <type> <name> <value>`, `startgroup`/`endgroup`, `shaders`,
  `animation_start/stop/step/curve/toggle/duration/reverse/loops`, `attach`,
  `output_texture`. Eventos: `cursor-trail-move`, `bell`, `focus-in`,
  `focus-out`, `user:<name>`. Shader:
  `fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32>`
  sobre preludio con `FxData`/`fx` y `fx_backbuffer/fx_a/fx_b/fx_persist/fx_sampler`;
  `var` sustituye `const NAME: <type> = ...;` tipados (grupo gana). Directorio:
  `shader_dir` o `$XDG_CONFIG_HOME/corvnox/shaders` / `$HOME/.config/corvnox/shaders`;
  máx 64 pipelines, 256 KiB por archivo, solo regulares; inválidos se omiten con
  avisos. El built-in `x-trail` porta x-lightning con `BOLT_*`/`SPARK_*`.
- Tabs: el botón `+` reserva espacio a la derecha; los cierres aparecen si
  `[ui.tabs].show_close_button` y `show_close` de la skin están activos y el slot
  es ancho; la tira consume clics para que el mouse reporting no los vea.
- El árbol de accesibilidad es un modelo puro; adaptador AT-SPI pendiente. La
  salida PTY en segundo plano estando inactivo espera el siguiente wake (sin fd-wait).
## Alcance Linux actual
Tabs/splits, bordes de foco, config/tema con recarga, `--config`, persistencia,
portapapeles/pegado, eventos del kernel, skins incorporadas/propias, pipeline de
imágenes, DPI, ratón/rueda, scrollbar, botones/config de tabs, compositor GPU con
glass interno y fallbacks de material, efectos/shaders, zoom, fullscreen, atajos,
paleta, settings, modos de titlebar, opacidad, motor de fuentes/bitmap y modelo de
accesibilidad están conectados. Pendiente: adaptador AT-SPI real, wake PTY por fd,
backends nativos macOS/Windows, empaquetado, bench de arranque e imágenes animadas.
