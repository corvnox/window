# window

Desktop GUI host for Corvnox Terminal.

## Development / Desarrollo

Use the pinned sibling repositories to build on Linux.
Utiliza los repositorios hermanos con revisiones fijadas para compilar en Linux.

    ./scripts/checkout-deps.sh
    cargo test --workspace --locked
    cargo run --locked

The Rust toolchain is defined in rust-toolchain.toml.
La versión de Rust está definida en rust-toolchain.toml.

## Window configuration / Configuración de ventana

Configuration file / Archivo de configuración:

    ~/.config/corvnox/corvnox.toml

Example / Ejemplo:

    [window]
    title = "Corvnox Terminal"
    width = 800
    height = 480

    [theme]
    background = "#151521"
    foreground = "#E4E2F0"
    cursor = "#C4A7E7"

    [font]
    path = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
    size = 18
    padding = 12

The font path is optional. Without it, the built-in bitmap font is used.
Font size and padding are expressed in pixels.

La ruta de la fuente es opcional. Si no se indica, se utiliza la fuente
integrada. El tamaño y los márgenes se expresan en píxeles.

The deps.lock file pins repository revisions and their owners.
El archivo deps.lock fija las revisiones y sus propietarios.

### Fallback fonts / Fuentes alternativas

Optional setting under the [font] section:

    fallback_paths = ["/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf"]

Up to four installed fallback fonts can be configured using absolute paths.

Se pueden configurar hasta cuatro fuentes alternativas instaladas
mediante rutas absolutas.

### ANSI palette / Paleta ANSI

    [theme.palette]
    blue = "#8AA9FF"
    bright_blue = "#B3C5FF"
    magenta = "#C4A7E7"
    green = "#9ECE6A"

All 16 ANSI colours can be customised. Unspecified colours retain their defaults.

Los 16 colores ANSI son personalizables. Los colores no especificados conservan sus valores predeterminados.

### Rendering benchmark / Prueba de rendimiento

    cargo test --release --locked -p corvnox-window -j 2 render_benchmark -- --ignored --nocapture --test-threads=1

Kali Linux ARM64 VM, software rendering, DejaVu Sans Mono 18 px.
Mean of 60 warm-cache renders per workload.

| Workload | Before | After |
| --- | ---: | ---: |
| Plain 80x24 | 0.922 ms | 0.533 ms |
| Plain 160x48 | 3.661 ms | 2.029 ms |
| Colored 80x24 | 0.820 ms | 0.621 ms |
| Colored 160x48 | 3.316 ms | 2.511 ms |

Colored workloads compare only the rectangle fill optimization.
Results exclude window presentation and PTY processing.

Mediciones del renderizador de software en una VM ARM64.
No incluyen la presentacion de la ventana ni el procesamiento PTY.
Los fondos de colores comparan solo la optimizacion de rectangulos.

### Presentation buffer benchmark / Copia del buffer

    cargo test --release --locked -p corvnox-window -j 2 presentation_copy_benchmark -- --ignored --nocapture --test-threads=1

| Resolution | Before | After |
| --- | ---: | ---: |
| 800x480 | 0.048 ms | 0.042 ms |
| 1600x960 | 0.199 ms | 0.177 ms |

Mean of 100 samples per implementation.
Measures CPU-side pixel copying, not compositor presentation.

Media de 100 muestras por implementacion.
Mide la copia de pixeles, no la presentacion del compositor.

### Clipboard support

- UTF-8 text paste via Ctrl+Shift+V.
- Optional right-click paste with CORVNOX_RIGHT_CLICK_PASTE=1.
- Single-line text, limited to 1 MiB.
- Control characters are rejected.
- Clipboard failures do not terminate the application.
- Clipboard access uses Arboard.
- Right-click paste verified on Kali Linux.
- Host-to-guest clipboard synchronization depends on the VM.
- Keyboard shortcut validation in UTM remains pending.

### Text selection

- Mouse drag selection with visual highlighting.
- Ctrl+Shift+C clipboard shortcut.
- Optional copy on selection with CORVNOX_COPY_ON_SELECT=1.
- Unicode wide-cell boundary handling.
- Soft-wrapped rows copied without artificial line breaks.
- Persistent clipboard ownership while Corvnox is running.
- Selection currently covers the visible grid only.
- Mouse copy and paste verified on Kali.
- Keyboard shortcuts in UTM remain pending validation.

### Scrollback viewport

- Read-only history rendering with mouse wheel navigation.
- Default kernel history capacity of 10,000 rows.
- Preserves historical text, colors and cell attributes.
- Allows selection and copying from historical rows.
- Returns to the live screen when typing or pasting.
- Hides the live cursor while browsing history.
- Disables history browsing on the alternate screen.
- Normal rendering retains its specialized rendering path.
- History position may shift when the bounded buffer evicts old rows.
- Wheel navigation and historical clipboard copy verified on Kali.

## Clipboard preferences

Optional settings in corvnox.toml:

    [clipboard]
    copy_on_select = true
    right_click_paste = true

Both options default to false.

Environment variables CORVNOX_COPY_ON_SELECT and
CORVNOX_RIGHT_CLICK_PASTE override the configuration
when set to 1 or 0.

Paste retains single-line text validation.
Verified on Kali Linux.

## Context menu

Right-click opens a software-rendered context menu when
right_click_paste is disabled.

- Copy: copies the current selection.
- Paste: inserts validated clipboard text.
- Select screen: selects the visible viewport.
- Menu colors follow the terminal theme.
- Copy is disabled when no selection exists.
- Escape dismisses the menu.
- Direct right-click paste remains configurable.

Menu actions are mouse-driven.
Verified interactively on Kali Linux.

## Scrollbar

An interactive themed scrollbar is enabled by default.

- Drag the thumb or click the track to navigate scrollback.
- The thumb reflects the visible history position.
- A reserved gutter prevents overlapping terminal text.
- The scrollbar is hidden without history and on the alternate screen.
- Set scrollbar = false in the window configuration to disable it.

Verified interactively on Kali Linux.

## History search

Open Find from the context menu or use Ctrl+Shift+F.

- Case-sensitive Unicode search.
- Streaming KMP matching across scrollback and live rows.
- Matches can span soft-wrapped lines.
- Enter or Prev navigates to older matches.
- Next navigates to newer matches.
- The active match is highlighted automatically.
- Search queries are limited to 256 bytes.
- The most recent 2048 matches are retained.
- An asterisk indicates truncated result retention.
- New terminal output invalidates existing results.
- Search is disabled on the alternate screen.

The mouse-driven search interface was verified on Kali Linux.
Keyboard shortcut delivery in UTM remains pending validation.
