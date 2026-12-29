# window — uso
[English](../en/03-usage.md) | Español

## Ejecutar
Desde el repositorio: `cd /home/x/github/corvnox/window && cargo run --release`. Compilar una vez: `cargo build --release && ./target/release/window`. Pasa `--config <path>` (o `--config=<path>`) para cargar y vigilar un TOML concreto; si no, se usa `$XDG_CONFIG_HOME/corvnox/window.conf` o `$HOME/.config/corvnox/window.conf`. Wayland: `WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window`. `window` lanza `$SHELL` (fallback `/bin/sh`) con `initial_cols`/`initial_rows` (120x36 celdas de 8x16 px por defecto más padding). El DPI escala métricas/padding/chrome; redimensionar actualiza la rejilla de cada pane.

## Configuración
TOML en la ruta por defecto o `--config <path>`. Si falta se usan defaults; claves desconocidas o valores/colores/enums/ids de skin inválidos fallan al arrancar con `config: ...`. La recarga consulta cada ~500 ms y conserva la última config válida ante errores. Claves superiores: `cell_width`/`cell_height` 1..=256, `padding` 0..=1024 (10 por defecto), `initial_cols` 1..=4096, `initial_rows` 1..=2048, `title`, `scrollback_lines` 0..=1_000_000, `opacity` 0.2..=1.0. `[ui]` acepta `tab_bar_height` 0..=512 (36 por defecto), `pane_gap` 0..=128, `pane_border`/`focus_border` 0..=64, `focus_ring` (false por defecto; true activa el anillo del panel activo), `tab_indicator` y `tab_width` 1..=4096. `pane_border = 0` y `focus_ring = false` (defecto) ocultan todos los bordes de panel.

```toml
titlebar_mode = "custom" # native | custom | hidden
[font]
size = 12                # 6..=128 (12 por defecto)
use_system = true        # false mantiene la fuente bitmap
family = "JetBrains Mono"  # coincidencia opcional por familia/nombre de archivo
path = "/usr/share/fonts/TTF/DejaVuSansMono.ttf" # TTF/OTF/TTC, tiene prioridad
[ui]
skin = "kitty"           # id incorporado o skins/<id>.toml propio
focus_ring = false       # true activa el anillo de foco del panel activo
pane_border = 0          # 0 = sin borde de panel (defecto)
[ui.modules]             # omitidas heredan los defaults de la skin
menu_bar = true
status_bar = true
sidebar = false
[theme]
preset = "berlin"        # berlin (defecto) | london (claro) | dracula | solarized-dark
background = "#000000"   # los overrides ganan al preset
focus = "#ffffff"
[clipboard]
osc52_write = false      # opt-in a escrituras OSC 52 acotadas (solo c/p, límite 1 MiB)
osc52_read = false       # opt-in a respuestas de lectura vacías; nunca envía texto
copy_on_select = false   # copia automáticamente una selección arrastrada
right_click_paste = false # clic derecho pega directo (igual pasa protección)
```
[ui.scrollbar]
mode = "line"           # hidden (solo rueda/touchpad) | line (defecto) | bar
line_width = 2          # px lógicos del modo line (1..=16)
bar_width = 12          # px lógicos del modo bar (3..=64)
margin = 2              # px lógicos desde el borde del panel (0..=64)
min_thumb = 24          # px lógicos mínimos del thumb (4..=256)

La fuente prefiere `[font].path` (TTF/OTF/TTC), luego `[font].family` (coincidencia sin distinguir mayúsculas por familia/archivo) y luego el descubrimiento del sistema; valores vacíos, sin coincidencia o no cargables vuelven al descubrimiento del sistema. Tokens de tema: `background`, `foreground`, `cursor`, `ui_background`, `ui_foreground`, `border`, `focus`, `selection_bg`, `selection_fg` (`#rrggbb`). Esquema: [Especificación](01-specification.md). Confirmar settings (`Enter`) escribe el TOML validado de forma atómica en la ruta activa (temporal hermano + rename, crea directorios padre, 0600 en Unix); si falla conserva el último archivo bueno y avisa, y no escribe si no hay ruta de config. Los atajos de ciclado de skins/módulos/titlebar quedan solo en memoria salvo confirmarlos en settings.

## Portapapeles, pegado y eventos del kernel
Las escrituras OSC 52 se deniegan por defecto. Con `osc52_write = true` solo se aceptan selecciones `c`/`p`; el payload usa base64 estricto con límite de 1 MiB decodificado, se rechaza UTF-8 inválido y se eliminan controles/bidi antes de escribir al portapapeles del sistema. Las lecturas OSC 52 nunca filtran el portapapeles: sin respuesta por defecto; `osc52_read = true` responde con una selección explícitamente vacía. El pegado se analiza antes de llegar al PTY sea cual sea el bracketed paste: CR/LF, caracteres de control o más de 256 KiB abren un modal "Paste protection" (`Enter`/`y` confirma, `Esc`/`n` cancela); texto imprimible de una línea se pega directo. El clic derecho abre el menú contextual tematizado Copy/Paste/Select screen; `right_click_paste = true` pega directo en su lugar, siempre con protección de pegado y solo si la terminal no reporta ratón. `copy_on_select = true` copia selecciones completadas al soltar. Los eventos del kernel actualizan estado acotado: títulos de tab saneados (refresca ventana/titlebar custom), cwd por pane, campana/atención (`request_user_attention` + estado), notificaciones solo en la barra de estado, progreso OSC 9;4 (estado `0` limpia), marca/exit code OSC 133 y enlaces OSC 8 validados sin apertura automática. La barra de estado y el estado de accesibilidad exponen cwd, progreso, campana, notas y códigos de salida sin romper el layout. Las etiquetas de pestaña usan `[ui.tabs].font_size`; `padding_x`/`padding_y` separan las pestañas de los bordes de la tira (también editable en el modal de settings). La rueda/touchpad desplaza el historial de forma natural en todos los modos (`[ui.scrollbar] mode = "hidden"` oculta la barra por completo); el modo `line` mínimo de 2 px por defecto (solo thumb, sin pista visible) y el opcional `bar` son arrastrables, toman tamaños de `[ui.scrollbar]` y derivan los colores del tema activo; el scroll funciona cuando el panel no está en modo mouse-reporting ni en pantalla alterna.

## Skins y skins propios
Las cuatro incorporadas (`macos-terminal`, `iterm2`, `kitty`, `powershell`) siguen siendo la base y se registran primero. Las skins propias son archivos declarativos `*.toml` en `$XDG_CONFIG_HOME/corvnox/skins` (o `$HOME/.config/corvnox/skins`), cargados al arrancar: solo `*.toml` regulares de nivel superior (sin recursión ni symlinks), ordenados, máximo 64 archivos de 64 KiB cada uno. Los inválidos, duplicados, demasiado grandes o ilegibles se omiten con un aviso y nunca entran en pánico; los nombres incorporados no se pueden sobrescribir (duplicados rechazados).

[ui.tabs]
font_size = 13          # tamaño de fuente de pestañas en px lógicos (6..=64)
padding_x = 14          # px lógicos desde bordes izquierdo/derecho de pestañas (0..=128)
padding_y = 5           # px lógicos desde bordes superior/inferior de pestañas (0..=64)
```toml
name = "aurora"          # requerido [a-z0-9_-], 1..=64, extremos alfanuméricos
label = "Aurora"         # opcional; claves omitidas heredan kitty
menu_enabled = true      # flag opcional de módulo
menu_labels = ["File", "Edit", "Help"] # encabezados desconocidos se omiten
[titlebar]
height = 36
[titlebar.controls]
side = "left"            # left | right
style = "glyphs"         # traffic-lights | glyphs | dots
[tabs]
style = "kitty-compact"  # mac-rounded | iterm-flat | kitty-compact | windows-slanted
accent = "bottom"        # none | top | bottom/line | dot
```

Todas las tablas usan `serde(default, deny_unknown_fields)`: titlebar, controls, tabs, spacing (`padding`, `pane_gap`, `pane_border`, `focus_border`, `corner_radius`), flags de módulos y menu_labels omitidos heredan kitty. Los estilos aceptan alias de `corvnox_skins` (recortados, sin distinguir mayúsculas). La validación rechaza nombres, etiquetas o entradas de menú vacíos o demasiado largos, caracteres de control, dimensiones/bordes en cero, dimensiones >4096, `title_scale` >16, `max_width < min_width` y `focus_border < pane_border`. Selecciona una skin propia con `[ui] skin = "aurora"`; un nombre desconocido registra un aviso y vuelve a `kitty` sin fallar. El ciclado (`Ctrl+Alt+]`/`[`, menús, settings, paleta) recorre incorporadas y luego propias. `[ui] tab_indicator` opcionalmente sobrescribe el indicador de pestaña activa (`none`, `top`, `bottom`/`line`, `dot`; omitido hereda el de la skin). `[ui.modules]` fija `titlebar`, `tab_bar`, `menu_bar`, `status_bar`, `sidebar`; `titlebar_mode = "custom"` dibuja los controles de la skin (semáforos a la izquierda en macOS/iTerm2, glifos a la derecha en kitty/PowerShell); `opacity` es best-effort.

## Imágenes, atajos y smoke
Kitty graphics (`\x1b_G...`, incl. `kitten icat`), Sixel (`\x1bP...q...\x1b\\`) e iTerm2 OSC 1337 `File=...` PNG se decodifican localmente con `corvnox-graphics`, se componen bajo el texto y quedan acotados por cuotas; las respuestas Kitty vuelven al PTY. La barra de menú es accionable; la sidebar lista tabs, skin y módulos; la barra de estado muestra rejilla/panes/tabs/skin más metadatos del kernel. Paleta: escribir, flechas, enter, esc. Settings: arriba/abajo, izquierda/derecha o +/- ajustan, espacio alterna/cicla, enter aplica+guarda, esc cancela. El event loop consulta cada ~8 ms mientras hay actividad reciente de PTY/entrada y cae al intervalo de recarga (500 ms) en reposo; entrada/redibujado despiertan de inmediato. La salida PTY en segundo plano estando totalmente inactivo se nota en el siguiente despertar (sin hook fd-wait aún).

| Teclas | Acción |
|---|---|
| `Ctrl+Shift+T` / `W` | Nuevo / cerrar tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Tab siguiente / anterior |
| `Ctrl+Shift+C` / `V` | Copiar selección-o-pantalla / pegar (protegido) |
| `Ctrl+Shift+D` / `E` / `X` | Split vertical / horizontal / cerrar pane |
| `Ctrl+Shift+]` / `[` | Foco pane siguiente / anterior |
| `Ctrl+Shift+=` / `-` / `0` | Zoom in / out / reset |
| `Ctrl+Shift+P` / `,` | Paleta / settings |
| `Ctrl+Alt+]` / `[` | Skin siguiente / anterior |
| `Ctrl+Alt+T/M/S/B/H` | Alternar módulos tab/menú/estado/sidebar/titlebar |
| `F11` / `Ctrl+Shift+Q` | Fullscreen / salir |

`WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke` imprime `WINDOW_SMOKE_OK frames=2` (10 s). `window [--smoke] [--config <path>] [--help] [--version]`. `config: ...` = TOML/rango/color/enum/id de skin inválido; `graphics: request adapter` = sin adaptador Vulkan/GLES; `window: ...` = winit no alcanza Wayland/X11. AT-SPI sigue pendiente; política de portapapeles, protección de pegado, persistencia de config y eventos del kernel están implementados.
