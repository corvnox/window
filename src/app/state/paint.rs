// SPDX-License-Identifier: GPL-3.0-or-later

//! Modern anti-aliased chrome, module and modal overlay painting.
//!
//! Everything visual outside terminal pixels is composed into one full-window
//! straight-alpha [`Canvas`] uploaded as an overlay view over the cached pane
//! surfaces. Shapes are anti-aliased rounded rectangles, circles, lines and
//! soft shadows; text uses the system sans-serif UI font through [`UiFont`].

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use corvnox_skins::{AccentPosition, ControlStyle, SkinDefinition};

use crate::config::{TabsConfig, parse_hex_color};
use crate::panes::Rect;
use crate::ui::{
    Canvas, ChromeGeometry, Color, ContextMenuColors, DropdownLayout, HeadingLayout, MenuGroup,
    PaletteState, SettingsState, TabBarLayoutSpec, TabColorOverride, TitlebarButton,
    TitlebarGeometry, UiFont, UiTheme, dropdown_layout, entries_for_group, heading_layout,
    indicator_metrics, layout_tab_bar, menu_groups, paint_active_indicator, tab_radius,
};

use super::AppState;
use super::events;
use super::paste_paint;
use super::render::PaneItem;

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub(super) chrome_bg: Color,
    pub(super) fg: Color,
    pub(super) muted: Color,
    pub(super) hairline: Color,
    pub(super) panel: Color,
    pub(super) recessed: Color,
    pub(super) accent: Color,
    pub(super) select: Color,
    pub(super) shadow: Color,
    pub(super) light: bool,
}

pub(super) fn theme_palette(theme: UiTheme) -> Palette {
    let ui_bg = Color::from_rgb(theme.ui_background);
    let fg = Color::from_rgb(theme.ui_foreground);
    let light = ui_bg.is_light();
    let white = Color::WHITE;
    let black = Color::BLACK;
    let panel = if light {
        ui_bg.mix(white, 72)
    } else {
        ui_bg.mix(white, 8)
    };
    let recessed = if light {
        ui_bg.mix(black, 8)
    } else {
        ui_bg.mix(black, 34)
    };
    let hairline = if light {
        ui_bg.mix(black, 18).with_alpha(170)
    } else {
        ui_bg.mix(white, 15).with_alpha(150)
    };
    let muted = fg.mix(ui_bg, 42);
    let accent = Color::from_rgb(theme.focus);
    let select = accent.mix(ui_bg, if light { 82 } else { 74 });
    Palette {
        chrome_bg: if light {
            ui_bg.mix(white, 18)
        } else {
            ui_bg.mix(white, 2)
        },
        fg,
        muted,
        hairline,
        panel,
        recessed,
        accent,
        select,
        shadow: Color::rgba(0, 0, 0, if light { 46 } else { 130 }),
        light,
    }
}

impl AppState {
    /// Rebuilds the cached chrome canvas iff the visual chrome state changed.
    /// Returns `true` when a new canvas was produced.
    pub(super) fn ensure_chrome_canvas(
        &mut self,
        width: u32,
        height: u32,
        panes: &[PaneItem],
    ) -> bool {
        let signature = self.chrome_signature(width, height);
        if self.chrome_canvas.is_some() && self.chrome_canvas_signature == signature {
            return false;
        }
        let canvas = self.render_chrome(width, height, panes);
        self.chrome_canvas = Some(canvas);
        self.chrome_canvas_signature = signature;
        true
    }

    fn chrome_signature(&self, width: u32, height: u32) -> u64 {
        let mut hasher = DefaultHasher::new();
        width.hash(&mut hasher);
        height.hash(&mut hasher);
        self.scale.to_bits().hash(&mut hasher);
        self.chrome.skin.hash(&mut hasher);
        self.chrome.titlebar_height.hash(&mut hasher);
        self.chrome.tab_bar_height.hash(&mut hasher);
        self.chrome.menu_bar_height.hash(&mut hasher);
        self.chrome.status_bar_height.hash(&mut hasher);
        self.chrome.sidebar_width.hash(&mut hasher);
        self.chrome.pane_gap.hash(&mut hasher);
        self.chrome.pane_border.hash(&mut hasher);
        self.chrome.focus_border.hash(&mut hasher);
        self.chrome.focus_ring.hash(&mut hasher);
        self.chrome.tab_width.hash(&mut hasher);
        self.active.hash(&mut hasher);
        self.config.title.hash(&mut hasher);
        self.config.ui.tab_width.hash(&mut hasher);
        self.config.ui.tabs.hash(&mut hasher);
        self.resolved_modules().hash(&mut hasher);
        for tab in &self.tabs {
            tab.title.hash(&mut hasher);
            tab.sessions.len().hash(&mut hasher);
            tab.layout.active().hash(&mut hasher);
            tab.events.attention().hash(&mut hasher);
            tab.events.notification().hash(&mut hasher);
            tab.color_override.hash(&mut hasher);
            if let Some(pane) = tab.events.pane(tab.layout.active()) {
                pane.cwd.hash(&mut hasher);
                pane.progress
                    .map(|progress| (progress.state, progress.percent))
                    .hash(&mut hasher);
            }
        }
        let theme = &self.config.theme;
        for value in [
            &theme.background,
            &theme.foreground,
            &theme.cursor,
            &theme.ui_background,
            &theme.ui_foreground,
            &theme.border,
            &theme.focus,
            &theme.selection_bg,
            &theme.selection_fg,
        ] {
            value.hash(&mut hasher);
        }
        self.titlebar_hover.hash(&mut hasher);
        self.context_menu.is_some().hash(&mut hasher);
        if let Some(menu) = self.context_menu {
            menu.anchor.x.to_bits().hash(&mut hasher);
            menu.anchor.y.to_bits().hash(&mut hasher);
            menu.hovered.hash(&mut hasher);
        }
        self.active_scrollbar().hash(&mut hasher);
        self.scrollbar_dragging().hash(&mut hasher);
        self.menu_open.hash(&mut hasher);
        if self.menu_open.is_some() {
            self.cursor.x.to_bits().hash(&mut hasher);
            self.cursor.y.to_bits().hash(&mut hasher);
        }
        self.history_search.is_some().hash(&mut hasher);
        if let Some(search) = &self.history_search {
            search.query().hash(&mut hasher);
            search.status().hash(&mut hasher);
            search.options().hash(&mut hasher);
        }
        let palette = &self.overlays.palette;
        palette.open.hash(&mut hasher);
        palette.query.hash(&mut hasher);
        palette.selected.hash(&mut hasher);
        let settings = &self.overlays.settings;
        settings.is_open().hash(&mut hasher);
        if settings.is_open() {
            settings.selected().hash(&mut hasher);
            format!("{:?}", settings.draft()).hash(&mut hasher);
        }
        let paste = &self.overlays.paste;
        paste.is_open().hash(&mut hasher);
        if paste.is_open() {
            paste.risk().hash(&mut hasher);
            paste.preview().hash(&mut hasher);
        }
        let (cols, rows) = self.grid_size();
        cols.hash(&mut hasher);
        rows.hash(&mut hasher);
        hasher.finish()
    }

    fn render_chrome(&mut self, width: u32, height: u32, panes: &[PaneItem]) -> Canvas {
        let theme = self.ui_theme;
        let colors = theme_palette(theme);
        let chrome = self.chrome.clone();
        let skin = chrome.skin.clone();
        let active = self.active;
        let scale = self.scale as f32;
        let base_bg = Color::from_rgb(theme.background);
        let context_menu = self.context_menu_model();
        let context_menu_hover = self.context_menu.and_then(|state| state.hovered);
        let scrollbar = self.active_scrollbar();
        let scrollbar_dragging = self.scrollbar_dragging();
        let tab_titles: Vec<String> = self.tabs.iter().map(|tab| tab.title.clone()).collect();
        let tab_pane_counts: Vec<usize> = self.tabs.iter().map(|tab| tab.sessions.len()).collect();
        let modules: Vec<&'static str> = self
            .resolved_modules()
            .iter()
            .map(|module| module.label())
            .collect();
        let tab_width_config = self.config.ui.tab_width;
        let tabs_config = self.config.ui.tabs.clone();
        let base_tab_colors = TabColorOverride::from_config(&tabs_config);
        let tab_colors: Vec<TabColorOverride> = self
            .tabs
            .iter()
            .map(|tab| {
                let cwd = tab
                    .events
                    .pane(tab.layout.active())
                    .and_then(|pane| pane.cwd.as_deref());
                self.tab_color_rules
                    .resolve(&base_tab_colors, &tab.title, cwd, &tab.color_override)
            })
            .collect();
        let title = self.window_title();
        let hover = self.titlebar_hover;
        let menu_open = self.menu_open;
        let cursor = self.cursor;
        let palette_state = self
            .overlays
            .palette_open()
            .then(|| self.overlays.palette.clone());
        let settings_state = self
            .overlays
            .settings_open()
            .then(|| self.overlays.settings.clone());
        let paste_state = self
            .overlays
            .paste_open()
            .then(|| self.overlays.paste.clone());
        let status_details = self
            .tabs
            .get(active)
            .map(|tab| events::status_details(&tab.events, tab.layout.active()))
            .unwrap_or_default();
        let (cols, rows) = self.grid_size();

        let mut canvas = Canvas::new(width, height);
        paint_panes(&mut canvas, &colors, panes, scale, base_bg, &chrome);
        if let Some(scrollbar) = scrollbar {
            scrollbar.paint(&mut canvas, base_bg, colors.accent, scrollbar_dragging);
        }

        let menu_rect = chrome.menu_bar_rect(width, height);
        let mut menu_groups_list: Vec<&'static MenuGroup> = Vec::new();
        let mut menu_headings: Vec<HeadingLayout> = Vec::new();
        if chrome.menu_bar_height > 0 && menu_rect.height > 0 {
            menu_groups_list = menu_groups(&skin);
            menu_headings = heading_layout(&mut self.ui_small, menu_rect, &menu_groups_list, scale);
            paint_menu_bar(
                &mut canvas,
                &colors,
                &mut self.ui_small,
                &menu_groups_list,
                &menu_headings,
                menu_open,
                cursor,
                scale,
            );
        }

        if chrome.titlebar_height > 0
            && let Some(geometry) = TitlebarGeometry::from_definition(
                width,
                chrome.titlebar_height,
                chrome.menu_bar_height,
                &skin,
                self.scale,
            )
        {
            paint_titlebar(
                &mut canvas,
                &colors,
                &mut self.ui_font,
                geometry,
                &skin,
                scale,
                &title,
                hover,
            );
        }

        if chrome.tab_bar_height > 0 {
            let bar = chrome.tab_bar_rect(width, height);
            if bar.width > 0 && bar.height > 0 {
                paint_tab_bar(
                    &mut canvas,
                    &colors,
                    &mut self.ui_tabs,
                    bar,
                    &skin,
                    scale,
                    &tab_titles,
                    active,
                    tab_width_config,
                    tabs_config,
                    &tab_colors,
                    chrome.tab_indicator,
                );
            }
        }

        if chrome.sidebar_width > 0 {
            let bar = chrome.sidebar_rect(width, height);
            if bar.width > 0 && bar.height > 0 {
                paint_sidebar(
                    &mut canvas,
                    &colors,
                    &mut self.ui_font,
                    &mut self.ui_small,
                    bar,
                    &skin,
                    scale,
                    &tab_titles,
                    &tab_pane_counts,
                    active,
                    &modules,
                );
            }
        }

        if chrome.status_bar_height > 0 {
            let bar = chrome.status_bar_rect(width, height);
            if bar.width > 0 && bar.height > 0 {
                let pane_suffix = if tab_pane_counts.get(active).copied().unwrap_or(1) == 1 {
                    ""
                } else {
                    "s"
                };
                let tab_suffix = if tab_titles.len() == 1 { "" } else { "s" };
                let mut text = format!(
                    "{cols}×{rows}   •   {}{} pane{pane_suffix}   •   {}{} tab{tab_suffix}   •   {}",
                    "",
                    tab_pane_counts.get(active).copied().unwrap_or(1),
                    "",
                    tab_titles.len(),
                    skin.label
                );
                for detail in &status_details {
                    text.push_str("   •   ");
                    text.push_str(detail);
                }
                paint_status_bar(&mut canvas, &colors, &mut self.ui_small, bar, &text, scale);
            }
        }

        if let Some(open_index) = menu_open
            && let Some(group) = menu_groups_list.get(open_index).copied()
        {
            let entries = entries_for_group(&self.skins, &skin, group);
            let anchor = menu_headings
                .iter()
                .find(|heading| heading.index == open_index)
                .map_or(menu_rect, |heading| heading.rect);
            let layout = dropdown_layout(
                &mut self.ui_font,
                &mut self.ui_small,
                anchor,
                &entries,
                width,
                height,
                scale,
            );
            paint_dropdown(
                &mut canvas,
                &colors,
                &mut self.ui_font,
                &mut self.ui_small,
                &layout,
                cursor,
                scale,
            );
        }

        if let Some(palette) = palette_state {
            paint_palette_overlay(
                &mut canvas,
                &colors,
                &mut self.ui_font,
                &mut self.ui_small,
                width,
                height,
                &palette,
                scale,
            );
        } else if let Some(settings) = settings_state {
            paint_settings_overlay(
                &mut canvas,
                &colors,
                &mut self.ui_font,
                &mut self.ui_small,
                width,
                height,
                &settings,
                scale,
            );
        } else if let Some(paste) = paste_state {
            paste_paint::paint_paste_overlay(
                &mut canvas,
                &colors,
                &mut self.ui_font,
                &mut self.ui_small,
                width,
                height,
                &paste,
                scale,
            );
        }
        if let Some(search) = &self.history_search
            && let Some(layout) = self.search_layout()
        {
            let panel = layout.panel;
            canvas.fill_rect(
                panel.x as i32,
                panel.y as i32,
                panel.width as i32,
                panel.height as i32,
                colors.panel,
            );
            let info = format!("Find: {}", search.query());
            let status = search.status();
            let status_width = self
                .ui_small
                .measure(&status)
                .saturating_add(8)
                .min(panel.width / 2);
            let y = center_y(panel.y as i32, layout.input_height, &self.ui_small);
            let _ = draw_text(
                &mut canvas,
                &mut self.ui_small,
                &info,
                panel.x as i32 + 4,
                y,
                colors.fg,
                panel.width.saturating_sub(status_width + 8),
                Align::Left,
            );
            let _ = draw_text(
                &mut canvas,
                &mut self.ui_small,
                &status,
                panel.x.saturating_add(panel.width - status_width) as i32,
                y,
                colors.muted,
                status_width.saturating_sub(4),
                Align::Right,
            );
            let options = search.options();
            let case = if options.case_sensitive {
                "Case: on"
            } else {
                "Case: off"
            };
            let word = if options.whole_word {
                "Word: on"
            } else {
                "Word: off"
            };
            let buttons = [
                ("Prev", false),
                ("Next", false),
                ("Close", false),
                (case, options.case_sensitive),
                (word, options.whole_word),
            ];
            for (rect, (label, active)) in layout.buttons.iter().zip(buttons) {
                canvas.fill_rect(
                    rect.x as i32,
                    rect.y as i32,
                    rect.width as i32,
                    rect.height as i32,
                    if active {
                        colors.select
                    } else {
                        colors.recessed
                    },
                );
                let y = center_y(rect.y as i32, rect.height, &self.ui_small);
                let _ = draw_text(
                    &mut canvas,
                    &mut self.ui_small,
                    label,
                    rect.x as i32,
                    y,
                    colors.fg,
                    rect.width,
                    Align::Center,
                );
            }
        }
        if let Some(context_menu) = context_menu {
            let menu_colors = ContextMenuColors {
                panel: colors.panel,
                foreground: colors.fg,
                muted: colors.muted,
                accent: colors.accent,
                shadow: colors.shadow,
                border: colors.hairline,
            };
            context_menu.paint(
                &mut canvas,
                &mut self.ui_small,
                menu_colors,
                self.scale,
                context_menu_hover,
            );
        }
        canvas
    }
}

#[derive(Clone, Copy)]
pub(super) enum Align {
    Left,
    Center,
    Right,
}

fn fit_text(font: &mut UiFont, text: &str, max_width: u32) -> String {
    if max_width == 0 || text.is_empty() {
        return String::new();
    }
    if font.measure(text) <= max_width {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    let ellipsis = '…';
    loop {
        while chars.last().is_some_and(|ch| *ch == ' ') {
            chars.pop();
        }
        if chars.is_empty() {
            return String::new();
        }
        let mut candidate: String = chars.iter().collect();
        candidate.push(ellipsis);
        if font.measure(&candidate) <= max_width {
            return candidate;
        }
        chars.pop();
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_text(
    canvas: &mut Canvas,
    font: &mut UiFont,
    text: &str,
    x: i32,
    y: i32,
    color: Color,
    max_width: u32,
    align: Align,
) -> u32 {
    let fitted = fit_text(font, text, max_width);
    if fitted.is_empty() {
        return 0;
    }
    let width = font.measure(&fitted);
    let dx = match align {
        Align::Left => x,
        Align::Center => x + (max_width as i32 - width as i32) / 2,
        Align::Right => x + max_width as i32 - width as i32,
    };
    canvas.text(font, &fitted, dx.max(x), y, color, max_width)
}

pub(super) fn center_y(top: i32, height: u32, font: &UiFont) -> i32 {
    top + ((height as i32 - font.height() as i32) / 2).max(0)
}

fn paint_panes(
    canvas: &mut Canvas,
    colors: &Palette,
    panes: &[PaneItem],
    scale: f32,
    base_bg: Color,
    chrome: &ChromeGeometry,
) {
    let radius_f = (8.0 * scale).round().max(2.0);
    let radius = radius_f as u32;
    for pane in panes {
        let x = pane.inner.x as f32;
        let y = pane.inner.y as f32;
        let w = pane.inner.width as f32;
        let h = pane.inner.height as f32;
        if w <= 2.0 || h <= 2.0 {
            continue;
        }
        if chrome.focus_ring || chrome.pane_border > 0 {
            canvas.shadow(
                x,
                y + 3.0 * scale,
                w,
                h,
                radius_f,
                12.0 * scale,
                colors.shadow,
            );
        }
        canvas.mask_rounded_corners(
            pane.inner.x as i32,
            pane.inner.y as i32,
            pane.inner.width,
            pane.inner.height,
            radius,
            base_bg,
        );
        if pane.active && chrome.focus_ring {
            canvas.rounded_rect_stroke(
                x - 2.0 * scale,
                y - 2.0 * scale,
                w + 4.0 * scale,
                h + 4.0 * scale,
                radius_f + 2.0 * scale,
                (3.5 * scale).max(2.5),
                colors.accent.with_alpha(28),
            );
            canvas.rounded_rect_stroke(
                x,
                y,
                w,
                h,
                radius_f,
                (1.2 * scale).max(1.0),
                colors.accent.with_alpha(200),
            );
        } else if chrome.pane_border > 0 {
            canvas.rounded_rect_stroke(
                x,
                y,
                w,
                h,
                radius_f,
                chrome.pane_border as f32,
                colors.hairline.with_alpha(150),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_menu_bar(
    canvas: &mut Canvas,
    colors: &Palette,
    small: &mut UiFont,
    groups: &[&MenuGroup],
    headings: &[HeadingLayout],
    open_index: Option<usize>,
    cursor: winit::dpi::PhysicalPosition<f64>,
    scale: f32,
) {
    let bar = headings.first().map_or_else(
        || Rect::new(0, 0, canvas.width(), 0),
        |heading| Rect::new(0, heading.rect.y, canvas.width(), heading.rect.height),
    );
    let x = bar.x as i32;
    let y = bar.y as i32;
    let w = bar.width as i32;
    let h = bar.height as i32;
    if h == 0 {
        return;
    }
    canvas.fill_rect(x, y, w, h, colors.chrome_bg.mix(colors.recessed, 12));
    canvas.fill_rect(x, y + h - 1, w, 1, colors.hairline.with_alpha(120));
    let text_y = center_y(y, bar.height, small);
    for heading in headings {
        let Some(group) = groups.get(heading.index) else {
            continue;
        };
        let rect = heading.rect;
        let active = open_index == Some(heading.index);
        let hovered = rect.contains_point(cursor.x, cursor.y) && open_index.is_some();
        if active || hovered {
            canvas.rounded_rect(
                rect.x as f32 + scale,
                rect.y as f32 + (3.0 * scale),
                (rect.width as f32 - 2.0 * scale).max(1.0),
                (rect.height as f32 - 6.0 * scale).max(1.0),
                (6.0 * scale).max(3.0),
                colors.select,
            );
        }
        let color = if active || hovered {
            colors.fg
        } else {
            colors.fg.mix(colors.muted, 22)
        };
        let pad = (10.0 * scale).max(6.0) as u32;
        if rect.width > pad * 2 {
            draw_text(
                canvas,
                small,
                group.title,
                rect.x as i32 + pad as i32,
                text_y,
                color,
                rect.width - pad * 2,
                Align::Center,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_dropdown(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    layout: &DropdownLayout,
    cursor: winit::dpi::PhysicalPosition<f64>,
    scale: f32,
) {
    let panel = layout.panel;
    if panel.width == 0 || panel.height == 0 {
        return;
    }
    let radius = (10.0 * scale).max(6.0);
    canvas.shadow(
        panel.x as f32,
        panel.y as f32 + 6.0 * scale,
        panel.width as f32,
        panel.height as f32,
        radius,
        18.0 * scale,
        colors.shadow.with_alpha(180),
    );
    canvas.rounded_rect(
        panel.x as f32,
        panel.y as f32,
        panel.width as f32,
        panel.height as f32,
        radius,
        colors.panel,
    );
    canvas.rounded_rect_stroke(
        panel.x as f32,
        panel.y as f32,
        panel.width as f32,
        panel.height as f32,
        radius,
        1.0,
        colors.hairline,
    );
    let pad = (8.0 * scale).round().max(4.0) as i32;
    for item in &layout.items {
        let rect = item.rect;
        let hovered = rect.contains_point(cursor.x, cursor.y);
        if hovered {
            canvas.rounded_rect(
                rect.x as f32 - 2.0 * scale,
                rect.y as f32 + 2.0 * scale,
                (rect.width as f32 + 4.0 * scale).max(1.0),
                (rect.height as f32 - 4.0 * scale).max(1.0),
                (6.0 * scale).max(3.0),
                colors.select,
            );
        }
        let text_y = center_y(rect.y as i32, rect.height, font);
        let shortcut_w = small.measure(item.entry.shortcut);
        let max_w = rect.width.max(1);
        let label_w = max_w.saturating_sub(shortcut_w.saturating_add(pad as u32 * 2));
        draw_text(
            canvas,
            font,
            item.entry.label,
            rect.x as i32 + pad,
            text_y,
            if hovered {
                colors.fg
            } else {
                colors.fg.mix(colors.muted, 20)
            },
            label_w.max(1),
            Align::Left,
        );
        if shortcut_w > 0 {
            let sy = center_y(rect.y as i32, rect.height, small);
            draw_text(
                canvas,
                small,
                item.entry.shortcut,
                rect.x as i32 + pad,
                sy,
                colors.muted,
                max_w.saturating_sub(pad as u32 * 2),
                Align::Right,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_titlebar(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    geometry: TitlebarGeometry,
    skin: &SkinDefinition,
    scale: f32,
    title: &str,
    hover: Option<TitlebarButton>,
) {
    let rect = geometry.rect();
    let x = rect.x as i32;
    let y = rect.y as i32;
    let w = rect.width as i32;
    let h = rect.height as i32;
    canvas.fill_rect(x, y, w, h, colors.chrome_bg);
    canvas.fill_rect(x, y + h - 1, w, 1, colors.hairline.with_alpha(110));
    let spec = skin.titlebar;
    let controls = spec.controls;
    for (index, (button, button_rect)) in geometry.buttons().into_iter().enumerate() {
        if button_rect.width == 0 || button_rect.height == 0 {
            continue;
        }
        let hovered = hover == Some(button) && index < 3;
        let bx = button_rect.x as f32;
        let by = button_rect.y as f32;
        let bw = button_rect.width as f32;
        let bh = button_rect.height as f32;
        let cx = bx + bw / 2.0;
        let cy = by + bh / 2.0;
        let icon_thickness = (1.5 * scale).max(1.3);
        match controls.style {
            ControlStyle::TrafficLights | ControlStyle::Dots => {
                let (fill, icon_color) = if controls.style == ControlStyle::TrafficLights {
                    let fill = match button {
                        TitlebarButton::Minimize => Color::rgb(254, 188, 46),
                        TitlebarButton::Maximize => Color::rgb(40, 200, 64),
                        TitlebarButton::Close => Color::rgb(255, 95, 86),
                    };
                    (fill, Color::rgba(40, 25, 15, 230))
                } else {
                    let fill = if hovered { colors.accent } else { colors.muted };
                    (fill, colors.chrome_bg)
                };
                let radius = (bw.min(bh) / 2.0).max(3.0);
                canvas.circle(
                    cx,
                    cy,
                    radius + 0.6,
                    Color::rgba(0, 0, 0, if colors.light { 55 } else { 110 }),
                );
                canvas.circle(
                    cx,
                    cy,
                    radius,
                    if hovered {
                        fill.mix(Color::WHITE, 18)
                    } else {
                        fill
                    },
                );
                if hovered || controls.style == ControlStyle::Dots {
                    paint_control_icon(
                        canvas,
                        button,
                        cx,
                        cy,
                        radius * 0.9,
                        icon_thickness,
                        icon_color,
                    );
                }
            }
            ControlStyle::Glyphs => {
                let hover_bg = if hovered {
                    colors.accent.with_alpha(46)
                } else {
                    Color::TRANSPARENT
                };
                if hovered {
                    canvas.rounded_rect(
                        bx + scale,
                        by + scale,
                        (bw - 2.0 * scale).max(1.0),
                        (bh - 2.0 * scale).max(1.0),
                        (5.0 * scale).max(3.0),
                        hover_bg,
                    );
                }
                let color = if hovered { colors.fg } else { colors.muted };
                let size = (bw.min(bh) * 0.23).max(2.5);
                paint_control_icon(canvas, button, cx, cy, size, icon_thickness, color);
            }
        }
    }
    if spec.show_title {
        let title_rect = geometry.title_rect();
        let pad = (12.0 * scale).max(6.0) as u32;
        if title_rect.width > pad * 2 {
            let text_y = center_y(title_rect.y as i32, title_rect.height, font);
            let max_w = title_rect.width - pad * 2;
            let align = if controls.title_centered {
                Align::Center
            } else {
                Align::Left
            };
            draw_text(
                canvas,
                font,
                title,
                title_rect.x as i32 + pad as i32,
                text_y,
                colors.fg.with_alpha(235),
                max_w,
                align,
            );
        }
    }
}

fn paint_control_icon(
    canvas: &mut Canvas,
    button: TitlebarButton,
    cx: f32,
    cy: f32,
    size: f32,
    thickness: f32,
    color: Color,
) {
    match button {
        TitlebarButton::Minimize => {
            canvas.line(cx - size, cy, cx + size, cy, thickness, color);
        }
        TitlebarButton::Maximize => {
            canvas.rounded_rect_stroke(
                cx - size,
                cy - size,
                size * 2.0,
                size * 2.0,
                size * 0.35,
                thickness,
                color,
            );
        }
        TitlebarButton::Close => {
            canvas.line(cx - size, cy - size, cx + size, cy + size, thickness, color);
            canvas.line(cx - size, cy + size, cx + size, cy - size, thickness, color);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_tab_bar(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    bar: Rect,
    skin: &SkinDefinition,
    scale: f32,
    tab_titles: &[String],
    active: usize,
    tab_width_config: u32,
    tabs: TabsConfig,
    tab_colors: &[TabColorOverride],
    indicator_override: Option<AccentPosition>,
) {
    let strip_bg = tabs
        .strip_bg
        .as_deref()
        .and_then(parse_hex_color)
        .map(|[r, g, b]| Color::rgb(r, g, b))
        .unwrap_or(colors.chrome_bg);
    let base_global = TabColorOverride::from_config(&tabs);
    let x = bar.x as i32;
    let y = bar.y as i32;
    let w = bar.width as i32;
    let h = bar.height as i32;
    canvas.fill_rect(x, y, w, h, strip_bg);
    canvas.fill_rect(x, y + h - 1, w, 1, colors.hairline.with_alpha(110));
    let spec = skin.tabs;
    let font_height = font.height();
    let geometry = layout_tab_bar(&TabBarLayoutSpec {
        bar,
        count: tab_titles.len(),
        active,
        max_tab_width: tab_width_config,
        tabs,
        tab_spec: spec,
        indicator_override,
        scale,
        font_height,
    });
    let radius = tab_radius(spec.style, scale);
    let indicator = indicator_override.unwrap_or(spec.accent);
    let metrics = indicator_metrics(indicator, scale);
    let close_thickness = (1.4 * scale).max(1.2);
    for (index, slot) in geometry.slots.iter().enumerate() {
        let pill = slot.pill;
        if pill.width == 0 || pill.height == 0 {
            continue;
        }
        let xf = pill.x as f32;
        let yf = pill.y as f32;
        let wf = pill.width as f32;
        let hf = pill.height as f32;
        let is_active = slot.active;
        let overrides = tab_colors.get(index).copied().unwrap_or(base_global);
        let active_bg = overrides.active_bg.unwrap_or(colors.panel);
        let active_fg = overrides.active_fg.unwrap_or(colors.fg);
        let inactive_bg = overrides.inactive_bg.unwrap_or_else(|| {
            colors
                .recessed
                .with_alpha(if colors.light { 90 } else { 120 })
        });
        let inactive_fg = overrides.inactive_fg.unwrap_or(colors.muted);
        let accent = overrides.accent.unwrap_or(colors.accent);
        if is_active {
            canvas.shadow(
                xf,
                yf + 1.5 * scale,
                wf,
                hf,
                radius,
                5.0 * scale,
                colors
                    .shadow
                    .with_alpha(if colors.light { 45 } else { 110 }),
            );
            canvas.rounded_rect(xf, yf, wf, hf, radius, active_bg);
            canvas.rounded_rect_stroke(xf, yf, wf, hf, radius, 1.0, colors.hairline);
            paint_active_indicator(canvas, accent, indicator, (xf, yf, wf, hf), scale, metrics);
        } else {
            canvas.rounded_rect(xf, yf, wf, hf, radius, inactive_bg);
        }
        let text_color = if is_active { active_fg } else { inactive_fg };
        if slot.text.width > 4 && slot.text.height > 4 {
            let text_y = center_y(slot.text.y as i32, slot.text.height, font);
            draw_text(
                canvas,
                font,
                tab_titles.get(index).map_or("", String::as_str),
                slot.text.x as i32,
                text_y,
                text_color,
                slot.text.width,
                Align::Left,
            );
        }
        if let Some(close) = slot.close {
            let cx = close.x as f32 + close.width as f32 / 2.0;
            let cy = close.y as f32 + close.height as f32 / 2.0;
            let s = (close.width as f32 * 0.18).max(2.2);
            let close_color = if is_active {
                active_fg.mix(colors.muted, 35)
            } else {
                inactive_fg.with_alpha(150)
            };
            canvas.line(cx - s, cy - s, cx + s, cy + s, close_thickness, close_color);
            canvas.line(cx - s, cy + s, cx + s, cy - s, close_thickness, close_color);
        }
    }
    if let Some(button) = geometry.new_button {
        paint_new_tab_button(canvas, colors, button, radius, scale);
    }
}

fn paint_new_tab_button(
    canvas: &mut Canvas,
    colors: &Palette,
    button: Rect,
    radius: f32,
    scale: f32,
) {
    if button.width == 0 || button.height == 0 {
        return;
    }
    let x = button.x as f32;
    let y = button.y as f32;
    let w = button.width as f32;
    let h = button.height as f32;
    let r = radius.min(w.min(h) * 0.5);
    canvas.rounded_rect(
        x,
        y,
        w,
        h,
        r,
        colors
            .recessed
            .with_alpha(if colors.light { 140 } else { 170 }),
    );
    canvas.rounded_rect_stroke(x, y, w, h, r, 1.0, colors.hairline.with_alpha(180));
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let arm = (w.min(h) * 0.2).max(2.0);
    let thickness = (1.7 * scale).max(1.3);
    let icon = colors.fg.mix(colors.muted, 30);
    canvas.line(cx - arm, cy, cx + arm, cy, thickness, icon);
    canvas.line(cx, cy - arm, cx, cy + arm, thickness, icon);
}

#[allow(clippy::too_many_arguments)]
fn paint_sidebar(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    bar: Rect,
    skin: &SkinDefinition,
    scale: f32,
    tab_titles: &[String],
    tab_pane_counts: &[usize],
    active: usize,
    modules: &[&'static str],
) {
    let x = bar.x as i32;
    let y = bar.y as i32;
    let w = bar.width as i32;
    let h = bar.height as i32;
    canvas.fill_rect(x, y, w, h, colors.panel);
    canvas.fill_rect(x + w - 1, y, 1, h, colors.hairline.with_alpha(140));
    let pad = (12.0 * scale).round().max(6.0) as i32;
    let row_h = (28.0 * scale).round().max(18.0) as i32;
    let left = x + pad;
    let content_w = (w - pad * 2).max(1) as u32;
    let bottom = y + h - pad;
    let mut cursor_y = y + pad;

    let draw_section =
        |canvas: &mut Canvas, small: &mut UiFont, label: &str, cursor_y: &mut i32| {
            if *cursor_y + small.height() as i32 > bottom {
                return false;
            }
            canvas.text(small, label, left, *cursor_y, colors.muted, content_w);
            *cursor_y += small.height() as i32 + (8.0 * scale).round().max(4.0) as i32;
            true
        };

    if draw_section(canvas, small, "TABS", &mut cursor_y) {
        for (index, title) in tab_titles.iter().enumerate() {
            if cursor_y + row_h > bottom {
                break;
            }
            let is_active = index == active;
            let row_rect_x = (left - (4.0 * scale) as i32) as f32;
            let row_rect_y = (cursor_y + (2.0 * scale) as i32) as f32;
            let row_w = (w - pad * 2 + (8.0 * scale) as i32).max(1) as f32;
            let row_h_f = (row_h as f32) - 4.0 * scale;
            if is_active {
                canvas.rounded_rect(
                    row_rect_x,
                    row_rect_y,
                    row_w,
                    row_h_f,
                    (6.0 * scale).max(3.0),
                    colors.select,
                );
                canvas.rounded_rect(
                    row_rect_x + 1.0,
                    row_rect_y + 3.0 * scale,
                    (2.5 * scale).max(2.0),
                    (row_h_f - 6.0 * scale).max(2.0),
                    1.5 * scale,
                    colors.accent,
                );
            }
            let text_x = left + (6.0 * scale).round() as i32;
            let text_w = (content_w.saturating_sub((8.0 * scale).round() as u32)).max(1);
            let text_y = center_y(cursor_y, row_h as u32, font);
            let panes = tab_pane_counts.get(index).copied().unwrap_or(1);
            let suffix = if panes > 1 {
                format!("  ·{panes}")
            } else {
                String::new()
            };
            let label = format!("{title}{suffix}");
            draw_text(
                canvas,
                font,
                &label,
                text_x,
                text_y,
                if is_active { colors.fg } else { colors.muted },
                text_w,
                Align::Left,
            );
            cursor_y += row_h;
        }
        cursor_y += (8.0 * scale).round().max(4.0) as i32;
    }
    if draw_section(canvas, small, "INTERFACE", &mut cursor_y) && cursor_y + row_h <= bottom {
        let text_y = center_y(cursor_y, row_h as u32, font);
        canvas.text(font, &skin.label, left, text_y, colors.fg, content_w);
        cursor_y += row_h + (8.0 * scale).round().max(4.0) as i32;
    }
    if draw_section(canvas, small, "MODULES", &mut cursor_y) {
        let dot_r = (2.5 * scale).max(1.8);
        for module in modules {
            if cursor_y + row_h > bottom {
                break;
            }
            let cy = cursor_y as f32 + row_h as f32 / 2.0;
            canvas.circle(left as f32 + dot_r + 2.0, cy, dot_r, colors.accent);
            let text_x = left + (16.0 * scale).round() as i32;
            let text_y = center_y(cursor_y, row_h as u32, font);
            draw_text(
                canvas,
                font,
                module,
                text_x,
                text_y,
                colors.fg.mix(colors.muted, 20),
                content_w.saturating_sub((16.0 * scale).round() as u32),
                Align::Left,
            );
            cursor_y += row_h;
        }
    }
}

fn paint_status_bar(
    canvas: &mut Canvas,
    colors: &Palette,
    small: &mut UiFont,
    bar: Rect,
    text: &str,
    scale: f32,
) {
    let x = bar.x as i32;
    let y = bar.y as i32;
    let w = bar.width as i32;
    let h = bar.height as i32;
    canvas.fill_rect(x, y, w, h, colors.chrome_bg.mix(colors.panel, 30));
    canvas.fill_rect(x, y, w, 1, colors.hairline.with_alpha(120));
    let pad = (10.0 * scale).round().max(6.0) as u32;
    if bar.width > pad * 2 {
        let text_y = center_y(y, bar.height, small);
        draw_text(
            canvas,
            small,
            text,
            x + pad as i32,
            text_y,
            colors.muted,
            bar.width - pad * 2,
            Align::Left,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_palette_overlay(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    width: u32,
    height: u32,
    palette: &PaletteState,
    scale: f32,
) {
    canvas.fill_rect(
        0,
        0,
        width as i32,
        height as i32,
        Color::rgba(0, 0, 0, if colors.light { 80 } else { 120 }),
    );
    let margin = (28.0 * scale).round().max(16.0) as u32;
    let panel_w = ((620.0 * scale).round() as u32)
        .min(width.saturating_sub(margin * 2))
        .max(220);
    let pad = (12.0 * scale).round().max(8.0) as u32;
    let row_h = (32.0 * scale).round().max(24.0) as u32;
    let search_h = (38.0 * scale).round().max(30.0) as u32;
    let filtered = palette.filtered();
    let visible_rows = filtered.len().clamp(1, 10);
    let panel_h = pad
        .saturating_add(search_h)
        .saturating_add(pad)
        .saturating_add(row_h.saturating_mul(visible_rows as u32))
        .saturating_add(pad)
        .min(height.saturating_sub(margin * 2).max(120));
    let panel_x = (width.saturating_sub(panel_w)) / 2;
    let panel_y = (margin as f32 + (height as f32 * 0.14))
        .min((height.saturating_sub(panel_h + margin)) as f32)
        .max(margin as f32) as u32;
    let radius = (14.0 * scale).max(8.0);
    canvas.shadow(
        panel_x as f32,
        panel_y as f32 + 8.0 * scale,
        panel_w as f32,
        panel_h as f32,
        radius,
        26.0 * scale,
        colors.shadow.with_alpha(190),
    );
    canvas.rounded_rect(
        panel_x as f32,
        panel_y as f32,
        panel_w as f32,
        panel_h as f32,
        radius,
        colors.panel,
    );
    canvas.rounded_rect_stroke(
        panel_x as f32,
        panel_y as f32,
        panel_w as f32,
        panel_h as f32,
        radius,
        1.0,
        colors.hairline,
    );
    let inner_x = panel_x + pad;
    let inner_w = panel_w.saturating_sub(pad * 2);
    let search_y = panel_y + pad;
    canvas.rounded_rect(
        inner_x as f32,
        search_y as f32,
        inner_w as f32,
        search_h as f32,
        (8.0 * scale).max(5.0),
        colors.recessed,
    );
    let query_color = if palette.query.is_empty() {
        colors.muted
    } else {
        colors.fg
    };
    let query_text = if palette.query.is_empty() {
        "Type a command…"
    } else {
        palette.query.as_str()
    };
    let qpad = (12.0 * scale).round().max(6.0) as i32;
    let qy = center_y(search_y as i32, search_h, font);
    draw_text(
        canvas,
        font,
        query_text,
        inner_x as i32 + qpad,
        qy,
        query_color,
        inner_w.saturating_sub(qpad as u32 * 2),
        Align::Left,
    );
    let rows_y = search_y + search_h + pad;
    if filtered.is_empty() {
        let y = center_y(rows_y as i32, row_h, font);
        canvas.text(
            font,
            "No matching commands",
            inner_x as i32 + qpad,
            y,
            colors.muted,
            inner_w.saturating_sub(qpad as u32),
        );
        return;
    }
    let selected = palette.selected_index();
    let max_rows =
        ((panel_h.saturating_sub(pad * 2 + search_h + pad)) / row_h.max(1)).max(1) as usize;
    let visible = filtered.len().min(max_rows);
    let start = if filtered.len() <= visible {
        0
    } else {
        selected
            .saturating_sub(visible / 2)
            .min(filtered.len() - visible)
    };
    for slot in 0..visible {
        let index = start + slot;
        let Some(command) = filtered.get(index) else {
            break;
        };
        let row_y = rows_y + row_h * slot as u32;
        let is_selected = index == selected;
        if is_selected {
            canvas.rounded_rect(
                (inner_x as i32 - 2) as f32,
                (row_y as i32 + 2) as f32,
                (inner_w + 4) as f32,
                (row_h.saturating_sub(4)) as f32,
                (7.0 * scale).max(4.0),
                colors.select,
            );
        }
        let text_y = center_y(row_y as i32, row_h, font);
        let shortcut_w = small.measure(command.shortcut).min(inner_w / 3);
        let label_w = inner_w.saturating_sub(shortcut_w.saturating_add(qpad as u32 * 2));
        draw_text(
            canvas,
            font,
            command.label,
            inner_x as i32 + qpad,
            text_y,
            if is_selected {
                colors.fg
            } else {
                colors.fg.mix(colors.muted, 28)
            },
            label_w.max(1),
            Align::Left,
        );
        if shortcut_w > 0 {
            let sy = center_y(row_y as i32, row_h, small);
            draw_text(
                canvas,
                small,
                command.shortcut,
                inner_x as i32 + qpad,
                sy,
                colors.muted,
                inner_w.saturating_sub(qpad as u32 * 2),
                Align::Right,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_settings_overlay(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    width: u32,
    height: u32,
    settings: &SettingsState,
    scale: f32,
) {
    canvas.fill_rect(
        0,
        0,
        width as i32,
        height as i32,
        Color::rgba(0, 0, 0, if colors.light { 80 } else { 120 }),
    );
    let margin = (28.0 * scale).round().max(16.0) as u32;
    let panel_w = ((620.0 * scale).round() as u32)
        .min(width.saturating_sub(margin * 2))
        .max(240);
    let pad = (14.0 * scale).round().max(8.0) as u32;
    let row_h = (32.0 * scale).round().max(24.0) as u32;
    let header_h = (44.0 * scale).round().max(30.0) as u32;
    let footer_h = (30.0 * scale).round().max(22.0) as u32;
    let count = settings.field_count();
    let max_rows = ((height.saturating_sub(margin * 2 + pad * 2 + header_h + footer_h))
        / row_h.max(1))
    .clamp(1, 12) as usize;
    let visible = count.min(max_rows);
    let panel_h = pad
        .saturating_add(header_h)
        .saturating_add(row_h.saturating_mul(visible as u32))
        .saturating_add(footer_h)
        .saturating_add(pad)
        .min(height.saturating_sub(margin * 2).max(160));
    let panel_x = (width.saturating_sub(panel_w)) / 2;
    let panel_y = (height.saturating_sub(panel_h)) / 2;
    let radius = (14.0 * scale).max(8.0);
    canvas.shadow(
        panel_x as f32,
        panel_y as f32 + 8.0 * scale,
        panel_w as f32,
        panel_h as f32,
        radius,
        26.0 * scale,
        colors.shadow.with_alpha(190),
    );
    canvas.rounded_rect(
        panel_x as f32,
        panel_y as f32,
        panel_w as f32,
        panel_h as f32,
        radius,
        colors.panel,
    );
    canvas.rounded_rect_stroke(
        panel_x as f32,
        panel_y as f32,
        panel_w as f32,
        panel_h as f32,
        radius,
        1.0,
        colors.hairline,
    );
    let inner_x = panel_x + pad;
    let inner_w = panel_w.saturating_sub(pad * 2);
    let qpad = (12.0 * scale).round().max(6.0) as i32;
    let title_y = panel_y + pad + ((header_h - font.height()) / 2);
    canvas.text(
        font,
        "Settings",
        inner_x as i32,
        title_y as i32,
        colors.fg,
        inner_w,
    );
    let divider_y = panel_y + pad + header_h - 2;
    canvas.fill_rect(
        inner_x as i32,
        divider_y as i32,
        inner_w as i32,
        1,
        colors.hairline.with_alpha(140),
    );
    let rows_y = divider_y + (10.0 * scale).round().max(4.0) as u32;
    let selected = settings.selected();
    let start = if count <= visible {
        0
    } else {
        selected.saturating_sub(visible / 2).min(count - visible)
    };
    for slot in 0..visible {
        let index = start + slot;
        let field = settings.field_at(index);
        let value = settings.value_of(field);
        let row_y = rows_y + row_h * slot as u32;
        let is_selected = index == selected;
        if is_selected {
            canvas.rounded_rect(
                (inner_x as i32 - 4) as f32,
                (row_y as i32 + 2) as f32,
                (inner_w + 8) as f32,
                (row_h.saturating_sub(4)) as f32,
                (7.0 * scale).max(4.0),
                colors.select,
            );
        }
        let text_y = center_y(row_y as i32, row_h, font);
        let value_w = small.measure(&value).min(inner_w / 2);
        let label_w = inner_w.saturating_sub(value_w.saturating_add(qpad as u32 * 3));
        draw_text(
            canvas,
            font,
            field.label(),
            inner_x as i32 + qpad,
            text_y,
            if is_selected {
                colors.fg
            } else {
                colors.fg.mix(colors.muted, 25)
            },
            label_w.max(1),
            Align::Left,
        );
        let vy = center_y(row_y as i32, row_h, small);
        draw_text(
            canvas,
            small,
            &value,
            inner_x as i32 + qpad,
            vy,
            if is_selected { colors.fg } else { colors.muted },
            inner_w.saturating_sub(qpad as u32 * 2),
            Align::Right,
        );
    }
    let hint = "Up/Down select   Left/Right adjust   Space toggle   Enter apply   Esc cancel";
    let hint_y = panel_y + panel_h - pad - footer_h + (10.0 * scale) as u32;
    draw_text(
        canvas,
        small,
        hint,
        inner_x as i32,
        center_y(hint_y as i32, footer_h.saturating_sub(10), small),
        colors.muted,
        inner_w,
        Align::Center,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_text_shortens_with_ellipsis() {
        let mut font = UiFont::system(13.0, 1.0);
        let text = "A very long command label that cannot fit";
        let wide = fit_text(&mut font, text, 10_000);
        assert_eq!(wide, text);
        let narrow = fit_text(&mut font, text, 60);
        assert!(narrow.ends_with('…'));
        assert!(font.measure(&narrow) <= 60);
        assert_eq!(fit_text(&mut font, text, 0), "");
    }

    fn preview_ppm(canvas: &Canvas) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", canvas.width(), canvas.height()).into_bytes();
        for pixel in canvas.rgba().as_chunks::<4>().0 {
            out.extend_from_slice(&pixel[..3]);
        }
        out
    }

    fn render_skin_preview(
        registry: &crate::config::SkinRegistry,
        name: &str,
        indicator: Option<&str>,
    ) -> Canvas {
        let (width, height) = (900_u32, 560_u32);
        let ui_config = crate::config::UiConfig {
            skin: name.to_owned(),
            tab_bar_height: 36,
            tab_indicator: indicator.map(str::to_owned),
            ..crate::config::UiConfig::default()
        };
        let chrome = crate::ui::ChromeGeometry::from_config_with_registry(
            &ui_config,
            crate::config::TitlebarMode::Custom,
            1.0,
            registry,
        );
        let theme = UiTheme::from_config(&crate::config::ThemeConfig::default());
        let colors = theme_palette(theme);
        let skin = chrome.skin.clone();
        let mut canvas = Canvas::new(width, height);
        canvas.fill_rect(
            0,
            0,
            width as i32,
            height as i32,
            Color::from_rgb(theme.background),
        );
        let mut font = UiFont::system(13.0, 1.0);
        let mut small = UiFont::system(11.0, 1.0);
        let content = chrome.content_rect(width, height);
        paint_panes(
            &mut canvas,
            &colors,
            &[PaneItem {
                id: crate::panes::PaneId::new(1),
                inner: content,
                active: true,
            }],
            1.0,
            Color::from_rgb(theme.background),
            &chrome,
        );
        let titles = vec![String::from("Tab 1"), String::from("Tab 2")];
        let groups = menu_groups(&skin);
        let menu_rect = chrome.menu_bar_rect(width, height);
        if chrome.menu_bar_height > 0 && menu_rect.height > 0 {
            let headings = heading_layout(&mut small, menu_rect, &groups, 1.0);
            paint_menu_bar(
                &mut canvas,
                &colors,
                &mut small,
                &groups,
                &headings,
                None,
                winit::dpi::PhysicalPosition::new(-1.0, -1.0),
                1.0,
            );
        }
        if chrome.titlebar_height > 0
            && let Some(geometry) = TitlebarGeometry::from_definition(
                width,
                chrome.titlebar_height,
                chrome.menu_bar_height,
                &skin,
                1.0,
            )
        {
            paint_titlebar(
                &mut canvas,
                &colors,
                &mut font,
                geometry,
                &skin,
                1.0,
                "Corvnox Terminal",
                None,
            );
        }
        if chrome.tab_bar_height > 0 {
            let bar = chrome.tab_bar_rect(width, height);
            paint_tab_bar(
                &mut canvas,
                &colors,
                &mut font,
                bar,
                &skin,
                1.0,
                &titles,
                0,
                ui_config.tab_width,
                ui_config.tabs.clone(),
                &[],
                None,
            );
        }
        if chrome.sidebar_width > 0 {
            let bar = chrome.sidebar_rect(width, height);
            let modules = ["Titlebar", "Tab bar", "Menu bar", "Status bar", "Sidebar"];
            paint_sidebar(
                &mut canvas,
                &colors,
                &mut font,
                &mut small,
                bar,
                &skin,
                1.0,
                &titles,
                &[2, 1],
                0,
                &modules,
            );
        }
        if chrome.status_bar_height > 0 {
            let bar = chrome.status_bar_rect(width, height);
            paint_status_bar(
                &mut canvas,
                &colors,
                &mut small,
                bar,
                "120x36   •   2 panes   •   2 tabs   •   Corvnox",
                1.0,
            );
        }
        canvas
    }

    #[test]
    fn skin_previews_render_to_ppm_for_inspection() {
        let (registry, _warnings) = crate::config::load_default_registry();
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("skin-previews");
        std::fs::create_dir_all(&dir).expect("create preview directory");
        for definition in registry.list() {
            let canvas = render_skin_preview(&registry, &definition.name, None);
            let path = dir.join(format!("{}.ppm", definition.name));
            std::fs::write(&path, preview_ppm(&canvas)).expect("write preview ppm");
            eprintln!("skin preview: {}", path.display());
            assert!(canvas.width() > 0 && canvas.height() > 0);
        }
        let dot = render_skin_preview(&registry, "kitty", Some("dot"));
        let dot_path = dir.join("kitty-dot.ppm");
        std::fs::write(&dot_path, preview_ppm(&dot)).expect("write dot preview ppm");
        eprintln!("skin preview: {}", dot_path.display());
    }

    #[test]
    fn palette_panel_and_canvas_clip_safely_on_tiny_windows() {
        let mut font = UiFont::system(13.0, 1.0);
        let mut small = UiFont::system(11.0, 1.0);
        let palette = theme_palette(UiTheme::from_config(&crate::config::ThemeConfig::default()));
        let mut canvas = Canvas::new(32, 24);
        let state = PaletteState::new();
        paint_palette_overlay(
            &mut canvas,
            &palette,
            &mut font,
            &mut small,
            32,
            24,
            &state,
            1.0,
        );
        assert_eq!(canvas.width(), 32);
    }
}
