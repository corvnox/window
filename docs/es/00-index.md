# window — índice

[English](../en/00-index.md) | Español · [Docs root](../README.md)

## Propósito

Host GUI de escritorio para Corvnox Terminal. `window` posee la ventana/event
loop del SO, la superficie GPU, las skins/módulos de UI intercambiables y el
enrutamiento de entrada; no contiene parser VT, pantalla, syscalls PTY ni
codificación de entrada.

## Hito actual

Host de escritorio Linux (Wayland primero, X11 vía winit):

- Loop `ApplicationHandler` de `winit 0.30`; titlebar nativo, custom u oculto,
  métricas/padding/chrome escalados por DPI y cuatro skins intercambiables
  (`macos-terminal`, `iterm2`, `kitty`, `powershell`) con controles de
  titlebar, estilos de tabs, etiquetas de menú y módulos por defecto propios.
  El chrome se pinta en un canvas RGBA antialias con fuente sans del sistema
  (`fonts::FontEngine::system_ui`), superficies redondeadas, sombras e iconos vectoriales.
- Módulos de UI acoplables/desacoplables: titlebar, barra de tabs, menú
  accionable, barra de estado inferior y sidebar izquierda; se alternan desde
  settings, paleta, menú o atajos `Ctrl+Alt+...`, con overrides en
  `[ui.modules]` que heredan los defaults de la skin si no se indican.
- Pipeline local de imágenes: el kernel reenvía eventos acotados de gráficos
  OSC 1337 (iTerm2), Sixel DCS y Kitty APC con cursor; `corvnox-graphics`
  decodifica PNG/zlib/base64 localmente con cuotas y colocaciones; los panes
  componen imágenes RGBA bajo los glifos vía `ImageLayer` de `corvnox-render`;
  las respuestas de consulta Kitty vuelven al PTY. Sin red ni crates externos.
- Config TOML en `$XDG_CONFIG_HOME/corvnox/window.conf` o
  `$HOME/.config/corvnox/window.conf`; defaults si falta; claves/valores/
  colores/enums/skins inválidos se rechazan. La recarga en vivo consulta cada
  ~500 ms y conserva la última config válida ante errores.
- Renderer software con tema presentado en superficie `wgpu 31`; vistas
  cacheadas por pane/chrome y subida solo de panes dirty; render paralelo de
  varios panes sin glifos del sistema. Motor local `fonts` con fallback bitmap.
- `SessionHost` directo por pane con shell real; salida PTY al kernel,
  respuestas, teclas, IME, foco y ratón/rueda al PTY; resize por pane; tabs,
  splits, selección, portapapeles, zoom, fullscreen, paleta, settings, temas,
  modelo de accesibilidad.
- `--smoke` prueba ventana + GPU + PTY + renderer (`WINDOW_SMOKE_OK frames=2`);
  verificado con las cuatro skins y con menú/estado/sidebar acoplados.
- macOS/Windows siguen siendo esqueletos. Pendiente: adaptador AT-SPI real,
  persistir settings a `window.conf`, backends reales macOS/Windows,
  empaquetado, bench de arranque e imágenes animadas.

## Mapa de documentación

1. [Especificación](01-specification.md) — módulos, contratos, flujo render/input.
2. [Compilación](02-build.md) — toolchain, deps, comandos, CI, pruebas.
3. [Uso](03-usage.md) — ejecución, config, atajos, smoke, diagnóstico.
4. [Requisitos](04-requirements.md) — requisitos, límites, cobertura, brechas.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0`; los fragmentos heredan `GPL-3.0-or-later`.
