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
  métricas/padding/chrome escalados por DPI y cuatro skins incorporadas
  (`macos-terminal`, `iterm2`, `kitty`, `powershell`) como perfiles base, más
  skins propias declarativas cargadas de `$XDG_CONFIG_HOME/corvnox/skins` (o
  `$HOME/.config/corvnox/skins`): `*.toml` regulares de nivel superior,
  ordenados, máximo 64 archivos de 64 KiB, DTO `serde(default,
  deny_unknown_fields)` que hereda kitty, validación `SkinDefinition`,
  inválidos/duplicados omitidos con avisos y nombres desconocidos en runtime
  caen a `kitty` con aviso. El chrome se pinta en un canvas RGBA antialias con
  fuente sans del sistema (`fonts::FontEngine::system_ui`), superficies
  redondeadas, sombras e iconos vectoriales.
- Módulos de UI acoplables/desacoplables: titlebar, barra de tabs, menú
  accionable, barra de estado inferior y sidebar izquierda; se alternan desde
  settings, paleta, menú o atajos `Ctrl+Alt+...`, con overrides en
  `[ui.modules]` que heredan los defaults de la skin si no se indican.
- Pipeline local de imágenes: el kernel reenvía eventos acotados de gráficos
  OSC 1337 (iTerm2), Sixel DCS y Kitty APC con cursor; `corvnox-graphics`
  decodifica PNG/zlib/base64 localmente con cuotas y colocaciones; los panes
  componen imágenes RGBA bajo los glifos vía `ImageLayer` de `corvnox-render`;
  las respuestas de consulta Kitty vuelven al PTY. Sin red ni crates externos.
- Config TOML en `$XDG_CONFIG_HOME/corvnox/window.conf`,
  `$HOME/.config/corvnox/window.conf` o `--config <path>`; defaults si falta;
  claves/valores/colores/enums/sintaxis de skin-id inválidos se rechazan; se
  validan ids de skins propias y `[font] family`/`path`. `[clipboard]` deniega
  OSC 52 lectura/escritura por defecto; confirmar settings persiste
  atómicamente en la ruta activa. La recarga consulta cada ~500 ms y conserva la
  última config válida; nombres de skin desconocidos caen a kitty.
- Renderer software con tema presentado en superficie `wgpu 31`; vistas
  cacheadas por pane/chrome y subida solo de panes dirty; render paralelo de
  varios panes sin glifos del sistema. Motor local `fonts` (ruta explícita,
  coincidencia por familia, descubrimiento del sistema) con fallback bitmap.
- `SessionHost` directo por pane con shell real; salida PTY al kernel,
  respuestas, teclas, IME, foco y ratón/rueda al PTY; resize por pane; tabs,
  splits, selección, política de portapapeles, protección de pegado, zoom,
  fullscreen, paleta, settings, temas, metadatos `CoreEvent` del kernel
  (título/cwd/campana/OSC 52/notificación/progreso/marca de shell/enlaces),
  pacing adaptativo del loop y modelo de accesibilidad.
- `--smoke` prueba ventana + GPU + PTY + renderer (`WINDOW_SMOKE_OK frames=2`);
  verificado con las cuatro skins y con menú/estado/sidebar acoplados.
- macOS/Windows siguen siendo esqueletos. Pendiente: adaptador AT-SPI real,
  wake PTY por fd en reposo, backends reales macOS/Windows, empaquetado, bench
  de arranque e imágenes animadas.

## Mapa de documentación

1. [Especificación](01-specification.md) — módulos, contratos, flujo render/input.
2. [Compilación](02-build.md) — toolchain, deps, comandos, CI, pruebas.
3. [Uso](03-usage.md) — ejecución, config, atajos, smoke, diagnóstico.
4. [Requisitos](04-requirements.md) — requisitos, límites, cobertura, brechas.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0`; los fragmentos heredan `GPL-3.0-or-later`.
