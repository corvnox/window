# window — índice

[English](../en/00-index.md) | Español · [Docs root](../README.md)

## Propósito

Host GUI de escritorio para Corvnox Terminal. `window` posee la ventana/event
loop del SO, composición/presentación GPU, skins/módulos de UI intercambiables,
efectos y enrutamiento de entrada; no contiene parser VT, pantalla, syscalls PTY
ni codificación de entrada.

## Hito actual

Host de escritorio Linux (Wayland primero, X11 vía winit):

- Loop `ApplicationHandler` de `winit 0.30`; titlebar nativo, custom u oculto,
  métricas/padding/chrome escalados por DPI, cuatro skins incorporadas
  (`macos-terminal`, `iterm2`, `kitty`, `powershell`) más skins propias
  declarativas de `$XDG_CONFIG_HOME/corvnox/skins` (o
  `$HOME/.config/corvnox/skins`): `*.toml` regulares de nivel superior,
  ordenados, máximo 64 archivos de 64 KiB, DTO con defaults kitty
  `deny_unknown_fields`, validación `SkinDefinition`, inválidos/duplicados
  omitidos con avisos y nombres desconocidos caen a `kitty`. El chrome se pinta
  en un canvas RGBA antialias con la fuente sans del sistema, superficies
  redondeadas, sombras e iconos vectoriales.
- Módulos acoplables/desacoplables: titlebar, barra de tabs, menú accionable,
  barra de estado y sidebar; se alternan desde settings, paleta, menú o atajos
  `Ctrl+Alt+...`, con overrides `[ui.modules]` que heredan defaults de la skin.
- Compositor/presentador GPU separados en `src/gpu/{presenter,compositor,material,
  scene,shaders}/`: escena offscreen RGBA sRGB premultiplicada limpiada con
  `background_opacity`, panes compuestos vía `surface.rgba()` source-over,
  overlay de chrome, glass/blur interno separable solo bajo chrome translúcido y
  present con opacidad global y alpha mode premultiplicado en Wayland. Los
  materiales de ventana se resuelven y aplican con
  `corvnox-platform::window_material` (pistas/fallback, sin fallar ante efectos
  no soportados); los hosts Linux/Windows/macOS viven en `src/hosts/`.
- Config `[ui.window]` (`background`, `opacity`, `blur`, `transparent_cells`,
  `transparency.{respect_reduced_transparency,fallback,prefer}`),
  `[ui.rendering]` (`prefer_font` default false; `box_drawing`, `block_elements`,
  `braille` default true controlan sprites geométricos) y `[ui.tabs]`
  (`show_new_button`, `show_close_button`) más `opacity` superior (multiplicador
  global 0.2..=1.0). El blur de Wayland (Hyprland/KWin) lo posee el compositor;
  Windows usa el adaptador DWM; vibrancy en macOS está pendiente y cae a sólido
  honestamente.
- Efectos en `src/effects/`: subconjunto acotado de `.pipeline` compatible con
  kitty (`textures`, `var`, grupos, listas de shaders, directivas de animación,
  `attach`, `output_texture`), directorio externo de shaders más `x-trail`
  embebido (porte de x-lightning con tunables `BOLT_*`/`SPARK_*`) y WGSL
  `effect_main` sobre el preludio `FxData`/`fx`; coste GPU cero si está
  desactivado o `shaders = []`.
- Botones de la tira de tabs: botón `+` de nueva pestaña y cierre por pestaña con
  estética de skin/tema, geometría/hit-test en `src/ui/tabs.rs`, clics en
  `src/app/state/tab_buttons.rs`; configurables en `[ui.tabs]`.
- Pipeline local de imágenes: eventos acotados OSC 1337/Sixel/Kitty decodificados
  por `corvnox-graphics` y compuestos bajo glifos vía `ImageLayer` de
  `corvnox-render`; respuestas Kitty vuelven al PTY.
- Config TOML en `$XDG_CONFIG_HOME/corvnox/window.conf`,
  `$HOME/.config/corvnox/window.conf` o `--config <path>`; defaults si falta;
  claves/valores/colores/enums/ids inválidos se rechazan; recarga cada ~500 ms
  conservando la última config válida; settings persiste atómicamente;
  `[clipboard]` deniega OSC 52 lectura/escritura por defecto.
- Renderer software con motor local `fonts` (ruta explícita, familia,
  descubrimiento, fallback Nerd/CJK) y bitmap; `[ui.rendering]` alimenta
  `RenderOptions` de `corvnox-render` (`prefer_font` y rangos de sprites); render paralelo de panes dirty sin glifos
  del sistema; tabs/splits, selección, portapapeles, protección de pegado, zoom,
  fullscreen, paleta, settings, temas, metadatos `CoreEvent`, pacing adaptativo
  y modelo de accesibilidad.
- `--smoke` prueba ventana + GPU + PTY + renderer (`WINDOW_SMOKE_OK frames=2`).
- macOS/Windows siguen siendo esqueletos (`src/hosts/{macos,windows}.rs`,
  `packaging/`); los materiales DWM de Windows están conectados vía `platform`.
  Pendiente: backends reales macOS/Windows, adaptador AT-SPI real, wake PTY por
  fd en reposo, empaquetado, bench de arranque e imágenes animadas.

## Mapa de documentación

1. [Especificación](01-specification.md) — módulos, contratos, flujo render/input.
2. [Compilación](02-build.md) — toolchain, deps, comandos, CI, pruebas.
3. [Uso](03-usage.md) — ejecución, config, efectos/shaders, atajos, smoke.
4. [Requisitos](04-requirements.md) — requisitos, límites, cobertura, brechas.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0`; los fragmentos heredan `GPL-3.0-or-later`.
