# window — uso
[English](../en/03-usage.md) | Español
## Ejecutar
Desde el repositorio: `cd /home/x/github/corvnox/window && cargo run --release`. Compilar una vez: `cargo build --release && ./target/release/window`. Pasa `--config <path>` (o `--config=<path>`) para cargar y vigilar un TOML concreto; si no, se usa `$XDG_CONFIG_HOME/corvnox/window.conf` o `$HOME/.config/corvnox/window.conf`. Wayland: `WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window`. `window` lanza `$SHELL` (fallback `/bin/sh`) con `initial_cols`/`initial_rows` (120x36 celdas de 8x16 px por defecto más padding). El DPI escala métricas/padding/chrome; redimensionar actualiza la rejilla de cada pane.
## Configuración
TOML en la ruta por defecto o `--config <path>`. Si falta se usan defaults; claves desconocidas o valores/colores/enums/ids inválidos fallan al arrancar con `config: ...`. La recarga consulta cada ~500 ms y conserva la última config válida. Claves superiores: `cell_width`/`cell_height` 1..=256, `padding` 0..=1024 (10 por defecto), `initial_cols` 1..=4096, `initial_rows` 1..=2048, `title`, `scrollback_lines` 0..=1_000_000, `opacity` 0.2..=1.0 (multiplicador global, 1.0 por defecto), `titlebar_mode` (`native` | `custom` | `hidden`). `[ui]` acepta `tab_bar_height` 0..=512 (36 por defecto), `pane_gap` 0..=128, `pane_border`/`focus_border` 0..=64, `focus_ring` (false por defecto), `tab_indicator`, `tab_width` 1..=4096, `skin`. `[ui.window]` (`background = solid|transparent|blur|acrylic|mica|vibrancy`, `solid` por defecto; `opacity` 0.0..=1.0 capa de fondo, 1.0 por defecto; `blur` false por defecto; `transparent_cells` false por defecto), `[ui.window.transparency]` (`respect_reduced_transparency` true por defecto; `fallback = solid|dim|none`, `solid` por defecto; `prefer` de fondo opcional), `[ui.rendering]` (`prefer_font` false por defecto prefiere glifos de fuente; `box_drawing`, `block_elements`, `braille` true por defecto controlan sprites geométricos para U+2500..=257F / U+2580..=259F / U+2800..=28FF), `[ui.tabs]` (`enabled` true por defecto; `font_size` 6..=64, `padding_x` 0..=128, `padding_y` 0..=64, `show_new_button`/`show_close_button` true; colores `#rrggbb` opcionales `strip_bg`, `active_bg`, `active_fg`, `inactive_bg`, `inactive_fg`, `accent`; reglas ordenadas `[[ui.tabs.color_rules]]` con wildcards `match_title`/`match_cwd` y esos colores, ganan reglas posteriores y override manual), `[ui.scrollbar]` (`mode = hidden|line|bar` y anchos/margen/thumb como antes).
```toml
titlebar_mode = "custom" # native | custom | hidden
opacity = 0.9            # multiplicador global 0.2..=1.0
[font]
size = 12                # 6..=128 (12 por defecto)
use_system = true        # false mantiene la fuente bitmap
family = "JetBrains Mono"  # coincidencia opcional por familia/archivo
path = "/usr/share/fonts/TTF/DejaVuSansMono.ttf" # TTF/OTF/TTC, tiene prioridad
[ui]
skin = "kitty"           # id incorporado o skins/<id>.toml propio
focus_ring = false       # true activa el anillo del panel activo
pane_border = 0          # 0 = sin borde de panel (defecto)
[ui.modules]             # omitidas heredan los defaults de la skin
menu_bar = true
status_bar = true
sidebar = false
[ui.window]
background = "blur"      # solid | transparent | blur | acrylic | mica | vibrancy
opacity = 0.85           # 0.0..=1.0 capa de fondo
blur = true              # false por defecto; glass interno si hay transparencia
transparent_cells = false
[ui.window.transparency]
respect_reduced_transparency = true
fallback = "solid"       # solid | dim | none
# prefer = "acrylic"     # override opcional de background
[ui.rendering]
prefer_font = false      # true prefiere glifos de fuente; sprites como fallback
box_drawing = true       # sprites geométricos para U+2500..=257F
block_elements = true    # U+2580..=259F
braille = true           # U+2800..=28FF
[ui.tabs]
enabled = true           # false oculta la barra de pestañas y sus botones
font_size = 13           # 6..=64; padding_x = 14, padding_y = 5 (texto arriba)
show_new_button = true   # show_close_button = true abajo
show_close_button = true
# colores opcionales: strip_bg/active_bg/active_fg/inactive_bg/inactive_fg/accent; [[ui.tabs.color_rules]] match_title/match_cwd por pestaña
[ui.scrollbar]
mode = "line"            # hidden | line (defecto) | bar
line_width = 2           # 1..=16; bar_width = 12 (3..=64)
margin = 2               # 0..=64; min_thumb = 24 (4..=256)
[effects]
enabled = true           # por defecto true; false/vacío = coste GPU cero
shaders = []             # por defecto []; ordenados, máx 16, 1..=64 chars [A-Za-z0-9._-]
# shader_dir = "/path/to/shaders" # por defecto XDG/HOME corvnox/shaders
allow_user_shaders = true # por defecto true; solo archivos regulares
animation_step_ms = 8    # por defecto 8, rango 1..=1000
[theme]
preset = "berlin"        # berlin (defecto) | london (claro) | dracula | solarized-dark
background = "#000000"   # los overrides ganan al preset
focus = "#ffffff"
[clipboard]
osc52_write = false      # opt-in a escrituras OSC 52 acotadas (solo c/p, 1 MiB)
osc52_read = false       # opt-in a lecturas vacías; nunca envía texto
copy_on_select = false   # copia automáticamente una selección arrastrada
right_click_paste = false # clic derecho pega directo (sigue protegido)
```
La fuente prefiere `[font].path` (TTF/OTF/TTC), luego `[font].family` (coincidencia sin mayúsculas) y luego el descubrimiento del sistema; valores vacíos/sin coincidencia/no cargables vuelven al descubrimiento. Tokens de tema: `background`, `foreground`, `cursor`, `ui_background`, `ui_foreground`, `border`, `focus`, `selection_bg`, `selection_fg` (`#rrggbb`). Confirmar settings (`Enter`) escribe el TOML validado de forma atómica (temporal hermano + rename, directorios padre, 0600 en Unix) en la ruta activa; si falla conserva el último archivo bueno y no escribe sin ruta. Los atajos de ciclado quedan solo en memoria salvo confirmarlos.
## Glass, materiales de ventana y efectos
`[ui.window]` mapea a `corvnox_platform::window_material` y resuelve `prefer` -> fondo/`blur` -> transparencia reducida -> capacidad -> fallback. El blur de Wayland lo posee el compositor (Hyprland/KWin reciben una pista de diagnóstico; GNOME/Sway/Wayland/X11 solo admiten transparencia; `reduced_transparency` es siempre false en Linux y nunca se editan reglas del compositor). Windows usa backdrops DWM; vibrancy en macOS está pendiente y cae honestamente a sólido. La `opacity` de fondo limpia la escena; la `opacity` superior multiplica en el pase de present; superficies opacas y fallbacks sólidos por transparencia reducida fuerzan ambas a 1.0. El glass interno (`blur` o material con blur) es un blur wgpu separable aplicado solo bajo chrome translúcido cuando la superficie admite alfa.
`[effects]` carga pipelines externos o embebidos solo si `enabled` y `shaders` no están vacíos. El formato es un subconjunto acotado compatible kitty: `textures a b persist`, `var <type> <name> <value>`, `startgroup`/`endgroup`, `shaders <name>...`, `animation_start/stop/step/curve/toggle/duration/reverse/loops`, `attach`, `output_texture default|a|b|persist`. Eventos: `cursor-trail-move`, `bell`, `focus-in`, `focus-out`, `user:<name>`. Los pipelines de usuario se resuelven como bundle `<dir>/<name>/<name>.pipeline` (shaders en la carpeta), plano heredado `<dir>/<name>.pipeline`, o ruta absoluta solo con `allow_user_shaders = true`, desde `shader_dir` o `$XDG_CONFIG_HOME/corvnox/shaders` / `$HOME/.config/corvnox/shaders`; solo archivos regulares, máx 64 pipelines y 256 KiB por archivo; pipelines/shaders inválidos se omiten con avisos. El built-in `x-trail` porta x-lightning con tunables `BOLT_*`/`SPARK_*`.
```text
# ~/.config/corvnox/shaders/crt/crt.pipeline (shader: crt/crt.wgsl)
textures a b persist
var float FLICKER 0.05
startgroup
    shaders crt
    var float SCAN 0.2
    animation_start cursor-trail-move|bell
    animation_stop 720
    animation_step 8
    animation_curve ease-out
    animation_reverse no
    animation_loops 0
    output_texture default
endgroup
```
Un shader es WGSL que define `fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32>`; el preludio aporta `FxData`/`fx`, `fx_backbuffer`, `fx_a`, `fx_b`, `fx_persist`, `fx_sampler` y helpers de muestreo. Los `var` del pipeline sustituyen `const NAME: <type> = ...;` tipados coincidentes (el grupo gana). Cada grupo tiene como máximo 8 shaders, 16 grupos, 64 vars por ámbito y 256 totales; los tiempos están en milisegundos (duración hasta 24 h).
## Tabs, portapapeles, atajos y smoke
`[ui.tabs].show_new_button` añade un botón `+` con la estética de la skin a la derecha de la tira (las tabs nunca lo solapan); `show_close_button` muestra un icono de cierre tematizado por tab cuando la skin lo permite y el slot es suficientemente ancho. Clic en `+` crea una tab, un icono de cierre cierra esa tab (cerrar la última sale) y un slot la activa; la tira consume estos clics para que el mouse reporting del terminal nunca los vea.
Las escrituras OSC 52 se deniegan por defecto; el opt-in solo acepta `c`/`p`, base64 estricto ≤1 MiB, UTF-8 válido y elimina controles/bidi. Las lecturas nunca filtran texto (sin respuesta o selección vacía explícita). El pegado se analiza antes del PTY sea cual sea el bracketed paste: CR/LF, controles o >256 KiB abren el modal de protección (`Enter`/`y` confirma, `Esc`/`n` cancela); texto imprimible de una línea pega directo. El clic derecho abre Copy/Paste/Select screen (`right_click_paste = true` pega directo, aún protegido); `copy_on_select` copia selecciones terminadas. Los `CoreEvent` del kernel actualizan estado acotado: títulos saneados, cwd por pane, campana/atención, notificaciones en barra de estado, progreso OSC 9;4, marcas OSC 133 y enlaces OSC 8 validados sin apertura automática. La barra de estado/a11y exponen cwd, progreso, campana, notas y exit codes sin romper el layout.

| Teclas | Acción |
|---|---|
| `Ctrl+Shift+T` / `W` | Nuevo / cerrar tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Tab siguiente / anterior |
| `Ctrl+Shift+C` / `V` | Copiar selección-o-pantalla / pegar (protegido) |
| `Ctrl+Shift+D` / `E` / `X` | Split vertical / horizontal / cerrar pane |
| `Ctrl+Shift+]` / `[` / `=` / `-` / `0` | Foco / zoom in / out / reset |
| `Ctrl+Shift+P` / `,` | Paleta / settings |
| `Ctrl+Alt+]` / `[` | Skin siguiente / anterior |
| `Ctrl+Alt+T/M/S/B/H` | Alternar módulos tab/menú/estado/sidebar/titlebar |
| `F11` / `Ctrl+Shift+Q` | Fullscreen / salir |

`WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke` imprime `WINDOW_SMOKE_OK frames=2` (10 s). `window [--smoke] [--config <path>] [--help] [--version]`. `config: ...` = TOML/rango/color/enum/id inválido; `graphics: request adapter` = sin adaptador Vulkan/GLES; `window: ...` = winit no alcanza Wayland/X11. AT-SPI sigue pendiente; el blur en Wayland lo aplica el compositor; los backends nativos macOS/Windows están pendientes.
