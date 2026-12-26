# window — uso

[English](../en/03-usage.md) | Español

## Ejecutar

Desde el repositorio: `cd /home/x/github/corvnox/window && cargo run --release`.
Compilar una vez: `cargo build --release && ./target/release/window`.
Wayland: `WINIT_UNIX_BACKEND=wayland WAYLAND_DISPLAY=wayland-1 ./target/release/window`.

`window` carga su config TOML y lanza `$SHELL` (fallback `/bin/sh`) con el
título y tamaño de `initial_cols`/`initial_rows` (120x36 celdas de 8x16 px por
defecto, más padding). El DPI escala métricas/padding/chrome; redimensionar
actualiza la rejilla PTY/kernel de cada pane.

## Configuración

TOML en `$XDG_CONFIG_HOME/corvnox/window.conf` o
`$HOME/.config/corvnox/window.conf`. Si falta se usan defaults. Claves, valores,
colores, enums o skins inválidos fallan al arrancar con `config: ...`. La
recarga en vivo consulta cada ~500 ms y conserva la última config válida.

```toml
cell_width = 8           # px lógicos, 1..=256 (celda fallback)
cell_height = 16         # px lógicos, 1..=256
padding = 0              # px lógicos, 0..=1024
initial_cols = 120       # 1..=4096
initial_rows = 36        # 1..=2048
title = "Corvnox Terminal"
scrollback_lines = 10000 # 0..=1000000
titlebar_mode = "custom" # native | custom | hidden
opacity = 1.0            # 0.2..=1.0
[font]
size = 16                # px lógicos, 6..=128
use_system = true        # motor local `fonts`; false mantiene bitmap
[ui]
skin = "kitty"           # macos-terminal | iterm2 | kitty | powershell
tab_bar_height = 28      # 0..=512 (0 oculta la franja)
pane_gap = 2             # 0..=128
pane_border = 1          # 0..=64
focus_border = 2         # 0..=64
tab_width = 180          # 1..=4096
[ui.modules]             # entradas omitidas heredan los defaults de la skin
menu_bar = false
status_bar = false
sidebar = false
[theme]
preset = "default"       # default | dracula | solarized-dark | light
background = "#0c0c0c"   # los overrides ganan al preset
focus = "#4fa3ff"
```

Tokens de tema: `background`, `foreground`, `cursor`, `ui_background`,
`ui_foreground`, `border`, `focus`, `selection_bg`, `selection_fg` (`#rrggbb`).
Las skins cambian controles/layout del titlebar, estilo de tabs, entradas de
menú y módulos por defecto; `[ui.modules]` fija `titlebar`, `tab_bar`,
`menu_bar`, `status_bar`, `sidebar` on/off (`None` hereda).
`titlebar_mode = "custom"` dibuja el titlebar de la skin (semáforos a la
izquierda en macOS/iTerm2, glifos a la derecha en kitty/PowerShell). `opacity`
es best-effort; compositores no soportados quedan opacos.
Esquema: [Especificación](01-specification.md).

## Imágenes y menús

Los protocolos de imagen funcionan en local sin crates externos: Kitty
graphics (`\x1b_G...`, incluye `kitten icat`), Sixel (`\x1bP...q...\x1b\\`) e
iTerm2 OSC 1337 `File=...` PNG se decodifican con `corvnox-graphics`, se
colocan en celdas y se componen bajo el texto; las respuestas de consulta Kitty
vuelven al PTY. Las cuotas acotan tamaño/cantidad/memoria. La barra de menú
opcional es accionable (clic en una entrada ejecuta su comando); la sidebar
lista tabs, skin y módulos acoplados; la barra de estado muestra rejilla,
panes, tabs y skin.

## Atajos

Paleta: escribir para filtrar, flechas, enter, esc. Settings: arriba/abajo
selecciona, izquierda/derecha o +/- ajusta, espacio alterna/cicla, enter aplica
en memoria, esc cancela.

| Teclas | Acción |
|---|---|
| `Ctrl+Shift+T` / `Ctrl+Shift+W` | Nuevo / cerrar tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Tab siguiente / anterior |
| `Ctrl+Shift+C` / `Ctrl+Shift+V` | Copiar selección-o-pantalla / pegar |
| `Ctrl+Shift+D` / `Ctrl+Shift+E` | Split vertical / horizontal |
| `Ctrl+Shift+X` | Cerrar pane enfocado |
| `Ctrl+Shift+]` / `Ctrl+Shift+[` | Foco pane siguiente / anterior |
| `Ctrl+Shift+=` / `-` / `0` | Zoom in / out / reset |
| `Ctrl+Shift+P` / `Ctrl+Shift+,` | Paleta / settings |
| `Ctrl+Alt+]` / `[` | Skin siguiente / anterior |
| `Ctrl+Alt+T` / `M` / `S` / `B` / `H` | Alternar módulos tab/menú/estado/sidebar/titlebar |
| `F11` / `Ctrl+Shift+Q` | Fullscreen / salir |

## Smoke y diagnóstico

`WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke`
imprime `WINDOW_SMOKE_OK frames=2` (timeout 10 s). `window [--smoke] [--help] [--version]`. `config: ...` = TOML/rango/color/enum/skin inválido;
`graphics: request adapter` = sin adaptador Vulkan/GLES; `window: ...` = winit
no alcanza Wayland/X11. Settings aplica en memoria; persistir a `window.conf`
y el adaptador AT-SPI siguen pendientes.
