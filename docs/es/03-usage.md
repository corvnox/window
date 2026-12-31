# window — uso
[English](../en/03-usage.md) | Español
## Ejecutar
Desde el repositorio: `cargo run --release` (desde la raíz del repositorio). Compilar una vez: `cargo build --release && ./target/release/window`. Pasa `--config <path>` (o `--config=<path>`) para cargar y vigilar un TOML concreto; si no, se usa `$XDG_CONFIG_HOME/corvnox/window.conf` o `$HOME/.config/corvnox/window.conf`. `window` lanza `$SHELL` (fallback `/bin/sh`) con `initial_cols`/`initial_rows` (120x36 celdas de 8x16 px por defecto más padding). El DPI escala métricas/padding/chrome; redimensionar actualiza la rejilla de cada pane. `--detached-tab` abre una ventana de pestaña separada (usada por tear-off).
## Configuración
TOML en la ruta por defecto o `--config <path>`. Si falta se usan defaults; claves desconocidas o valores/colores/enums/ids inválidos fallan al arrancar con `config: ...`. La recarga consulta cada ~500 ms y conserva la última config válida. Claves base: `cell_width`/`cell_height` 1..=256, `padding` 0..=1024 (10), `initial_cols` 1..=4096, `initial_rows` 1..=2048, `title`, `scrollback_lines` 0..=1_000_000, `opacity` 0.2..=1.0, `titlebar_mode` (`native`|`custom`|`hidden`). `[ui]` acepta `tab_bar_height` 0..=512, `pane_gap` 0..=128, `pane_border`/`focus_border` 0..=64, `focus_ring`, `tab_indicator`, `tab_width` 1..=4096, `skin`. `[ui.window]` (`background = solid|transparent|blur|acrylic|mica|vibrancy`, `opacity` 0.0..=1.0, `blur`, `transparent_cells`), `[ui.window.transparency]` (`respect_reduced_transparency`, `fallback = solid|dim|none`, `prefer`), `[ui.rendering]` (`prefer_font`, `box_drawing`, `block_elements`, `braille`), `[ui.tabs]` (`enabled`, `font_size` 6..=64, `padding_x` 0..=128, `padding_y` 0..=64, `show_new_button`, `show_close_button`, colores `#rrggbb` opcionales y `[[ui.tabs.color_rules]]` ordenadas con `match_title`/`match_cwd`; el override manual gana), `[ui.scrollbar]` (`mode = hidden|line|bar`, anchos/margen/min thumb).
```toml
titlebar_mode = "custom" # native | custom | hidden
opacity = 0.9            # 0.2..=1.0
[font]
size = 12                # 6..=128
use_system = true        # false mantiene la fuente bitmap
family = "JetBrains Mono"
path = "/usr/share/fonts/TTF/DejaVuSansMono.ttf"
[theme]
preset = "berlin"        # berlin | london | dracula | solarized-dark
[clipboard]
osc52_write = false      # opt-in escrituras OSC 52 acotadas (c/p, 1 MiB)
osc52_read = false       # opt-in respuestas vacías; nunca filtra el portapapeles
copy_on_select = false
right_click_paste = false # pegado directo aún protegido
[effects]
enabled = true
shaders = []             # ordenados, máx 16 nombres, 1..=64 chars
allow_user_shaders = true
animation_step_ms = 8    # 1..=1000
```
## Configuración de funcionalidades Fase 1
Todas las tablas nuevas usan `serde(default, deny_unknown_fields)`, se validan por rangos y por defecto conservan el comportamiento actual: `[blocks]` (`enabled=true`, `max_blocks=256`), `[shell_integration]` (`enabled=true`, `install_shell=true`, `install_terminfo=true`, `shell_dir`/`terminfo_dir` opcionales; copia assets embebidos de session, nunca los ejecuta), `[search]` (`default_case_sensitive=true`, `default_whole_word=false`, `max_matches=2048`), `[copy_mode]` (`enabled=true`, `page_lines=10`), `[links]` (`enabled=true`, `require_confirmation=true`, `hover_underline=true`, `allowed_schemes=["http","https","mailto"]` máx 8), `[notifications]` (`enabled=true`, `center_enabled=true`, `quiet_bells=true`, `max_items=64`), `[restore]` (`enabled=false`, `save_on_change=false`, `restore_cwd=true`, `max_tabs=16`, `max_panes_per_tab=16`; estado XDG 0600, solo metadatos, sin portapapeles/secretos), `[panes]` (`keyboard_step=0.05`, `divider_hit_px=4`, `max_saved_layouts=16`, `max_panes_per_tab=16`, `per_pane_zoom=true`), `[tabs]` (`rename_enabled=true`, `max_title_chars=64`, `pin_blocks_close=true`, `pin_keep_first=true`, `overflow_scroll=true`, `quick_selector_max=12`, `manual_color_enabled=true`, `allow_detach=true`, `detach_spawn=true`), `[profiles]` (`enabled=true`, `directory` XDG `corvnox/profiles`, `max_profiles=32`, `max_file_bytes=16384`, entradas embebidas `[[profiles.entries]]` con `name`, `shell`, `cwd`, `env_allowlist`, `theme`; nombres de env tipo secreto rechazados), `[a11y]` (`enabled=true`, `atspi_bridge=false`, `include_ime=true`, `max_nodes=512`), `[motion]` (`respect_reduced_motion=true`, `reduced=false`, `scale_percent=100`), `[cursor]` (`shape = block|bar|underline`, `blink=true`, `style = compress|blink|steady|expand` default `compress`, `blink_period_ms = 1000` in `200..=5000`), `[quake]` (`enabled=false`, `width_percent=80`, `height_percent=40`, `top=true`, `focus_on_show=true`), `[broadcast]` (`enabled=false`, `max_panes=8`), `[export]` (`enabled=true`, `max_bytes=262144`, `path` opcional), `[ssh_panel]` (`enabled=false`, `helper="corvnox-ssh"`, `allow_network=false`, `allow_spawn=false`, `timeout_ms=1500`, `max_profiles=32`, `max_output_bytes=65536`; helper detectado en PATH, `list`/`show` por subproceso acotado, conectar exige ambas capacidades y confirmación, sin contraseñas/claves, oculto si falta), `[plugins]` (`enabled=false`, `max_surfaces=8`, `max_widgets=16`, `surfaces=[]` admite `status|sidebar|overlay`; solo declarativo, sin ABI nativa), `[shortcuts]` (`enabled=true`, `[[shortcuts.bindings]]` con acción válida y chord tipo `Ctrl+Shift+Y`, máx 32), `[gallery]` (`enabled=true`, `live_preview=true`, `max_skins=64`).
## Glass, materiales de ventana y efectos
`[ui.window]` mapea a `corvnox_platform::window_material` y resuelve `prefer` -> fondo/`blur` -> transparencia reducida -> capacidad -> fallback. El blur de Wayland lo posee el compositor (Hyprland/KWin reciben una pista de diagnóstico; GNOME/Sway/Wayland/X11 solo admiten transparencia; `reduced_transparency` es siempre false en Linux y nunca se editan reglas del compositor). Windows usa backdrops DWM; vibrancy en macOS está pendiente y cae a sólido. La `opacity` de fondo limpia la escena; la `opacity` superior multiplica en el pase de present; superficies opacas y fallbacks sólidos fuerzan ambas a 1.0. El glass interno (`blur` o material con blur) es un blur wgpu separable bajo chrome translúcido cuando la superficie admite alfa. El movimiento reducido (`[motion]`) pone la escala de animación a cero cuando se solicita y se respeta.
`[effects]` carga pipelines externos o embebidos solo si `enabled` y `shaders` no están vacíos. Formato: `textures a b persist`, `var <type> <name> <value>`, `startgroup`/`endgroup`, `shaders <name>...`, `animation_start/stop/step/curve/toggle/duration/reverse/loops`, `attach`, `output_texture default|a|b|persist`. Eventos: `cursor-trail-move`, `bell`, `focus-in`, `focus-out`, `user:<name>`. Los pipelines de usuario se resuelven como `<dir>/<name>/<name>.pipeline`, plano `<dir>/<name>.pipeline` o ruta absoluta solo con `allow_user_shaders = true`, desde `shader_dir` o XDG `corvnox/shaders`; solo archivos regulares, máx 64 pipelines y 256 KiB cada uno; entradas inválidas se omiten con avisos. `x-trail` integra x-lightning con tunables `BOLT_*`/`SPARK_*`.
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
Un shader es WGSL que define `fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32>`; el preludio aporta `FxData`/`fx`, backbuffer, texturas persistentes, sampler y helpers. Los `var` del pipeline sustituyen `const NAME: <type> = ...;` tipados coincidentes (el grupo gana). Cada grupo tiene como máximo 8 shaders, 16 grupos, 64 vars por ámbito y 256 totales; los tiempos están en milisegundos.
## Funciones diarias, pestañas, enlaces, accesibilidad y smoke
Los bloques de comando son historiales acotados por pane desde marcas OSC 133 `A/B/C/D` (texto de comando/salida saneado y exit status); las acciones de paleta navegan anterior/siguiente, copian comando/salida y saltan al prompt. Las pestañas admiten renombrado manual saneado (`F2` o paleta), fijar/desfijar (`F4`; una pestaña fijada bloquea cierre y queda primero según config), reordenar izquierda/derecha (`Ctrl+Shift+PageUp/PageDown`), separar a ventana `--detached-tab`, selector rápido/overflow (`F5`) y ciclo de color manual que gana a las reglas. Los divisores de pane se arrastran con ratón y redimensionan por teclado; los layouts guardados son con nombre/acotados y el zoom por panel se alterna independiente (`F6`). Restore guarda layout/cwd/título acotados de forma atómica (`0600`, estado XDG) y restaura al arrancar si `[restore].enabled`; estado corrupto/inseguro se ignora. Los enlaces muestran hover, nunca se abren solos, piden confirmación mostrando la URI saneada bajo la allowlist de esquemas y aparecen en el menú contextual. Búsqueda siguiente/anterior (`F3`/`Shift+F3` o paleta) y salto a bloque usan filtros/límite configurados. Copy mode (`F7`) mueve por carácter/línea/página, extiende con Espacio, copia con Enter/Ctrl+C y sale con Esc/q. Las rutas soltadas se citan/sanean y confirman antes de pegar; notificaciones/campanas se recogen en un centro acotado (`F9` o paleta). Los perfiles abren pestañas con env/cwd/tema permitidos; exportar scrollback escribe texto saneado acotado. Quick terminal/dropdown (`[quake]`), broadcast opt-in (`[broadcast]`), atajos configurables, galería de temas/skins con preview/aplicación en vivo, panel SSH opcional y superficies de plugins declarativas están conectados. La accesibilidad expone pestañas, paneles, foco, controles nuevos, estado IME y notificaciones; `[a11y].atspi_bridge` mapea el árbol determinista a una costura de adaptador AT-SPI sin dependencias (un adaptador D-Bus real requiere dependencia opcional fuera de proceso; el build por defecto sigue sin dependencias). Instalar integración de shell copia assets embebidos de shell/terminfo de `corvnox-session` tras confirmación.
Las escrituras OSC 52 se deniegan por defecto; el opt-in solo acepta `c`/`p`, base64 estricto ≤1 MiB, UTF-8 válido y elimina controles/bidi. Las lecturas nunca filtran texto (sin respuesta o selección vacía explícita). El pegado se analiza antes del PTY sea cual sea bracketed paste: CR/LF, controles o >256 KiB abren el modal de protección (`Enter`/`y` confirma, `Esc`/`n` cancela); texto imprimible de una línea pega directo. Clic derecho abre el menú tematizado (Copy, Paste, Select screen, Find..., y Open/Copy link al pasar sobre un enlace) o pega directo con `right_click_paste = true` (aún protegido); `copy_on_select` copia selecciones terminadas. Los `CoreEvent` actualizan estado acotado: títulos saneados, cwd por pane, campana/atención, notificaciones, progreso OSC 9;4, marcas/bloques OSC 133 y enlaces OSC 8 validados sin apertura automática. La barra de estado/a11y exponen cwd, progreso, campana, notas, exit codes y estado de funciones.

| Teclas | Acción |
|---|---|
| `Ctrl+Shift+T` / `W` | Nueva / cerrar pestaña |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Pestaña siguiente / anterior |
| `Ctrl+Shift+C` / `V` | Copiar selección-o-pantalla / pegar (protegido) |
| `Ctrl+Shift+D` / `E` / `X` | Split vertical / horizontal / cerrar pane |
| `Ctrl+Shift+]` / `[` / `=` / `-` / `0` | Foco / zoom in / out / reset |
| `Ctrl+Shift+P` / `,` | Paleta / settings |
| `F2` / `F3` / `F4` / `F5` / `F6` / `F7` / `F8` / `F9` | Renombrar / Buscar siguiente / Fijar / Tabs rápidas / Zoom panel / Copy mode / Quick terminal / Notificaciones |
| `Ctrl+Shift+R` / `Z` / `B` / `L` / `O` | Renombrar / Zoom panel / Broadcast / Tabs rápidas / Abrir enlace |
| `Ctrl+Alt+]` / `[` / `Q` / `N` / `R` | Skins / quick terminal / notificaciones / exportar |
| `Ctrl+Alt+T/M/S/B/H` | Alternar módulos tab/menú/estado/sidebar/titlebar |
| `F11` / `Ctrl+Shift+Q` | Fullscreen / salir |

`WAYLAND_DISPLAY=wayland-1 WINIT_UNIX_BACKEND=wayland cargo run -- --smoke` imprime `WINDOW_SMOKE_OK frames=2` (10 s). `window [--smoke] [--detached-tab] [--config <path>] [--help] [--version]`. `config: ...` = TOML/rango/color/enum/skin id/acción/chord inválido; `graphics: request adapter` = sin adaptador Vulkan/GLES; `window: ...` = winit no alcanza Wayland/X11. El blur en Wayland lo aplica el compositor; los backends nativos macOS/Windows están pendientes.
