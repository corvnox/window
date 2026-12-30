// SPDX-License-Identifier: GPL-3.0-or-later

//! History search commands, input ownership and panel geometry.

use winit::event::{ElementState, MouseButton};
use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::error::WindowError;
use crate::panes::Rect;
use crate::ui::search::{SearchDirection, SearchOption, SearchState};

use super::AppState;

#[derive(Clone, Copy)]
pub(super) struct SearchLayout {
    pub(super) panel: Rect,
    pub(super) buttons: [Rect; 5],
    pub(super) input_height: u32,
}

impl SearchLayout {
    pub(super) fn new(pane: Rect, scale: f64) -> Option<Self> {
        let scale = scale.clamp(1.0, 4.0);
        let width = pane.width.min((420.0 * scale).round() as u32);
        let height = pane.height.min((104.0 * scale).round() as u32);
        if width < 3 || height < 3 {
            return None;
        }
        let x = pane.x.saturating_add(pane.width - width);
        let y = pane.y;
        let panel = Rect::new(x, y, width, height);
        let input_height = height / 3;
        let button_y = y.saturating_add(input_height);
        let button_height = height / 3;
        let option_y = button_y.saturating_add(button_height);
        let option_height = height - input_height - button_height;
        let third = width / 3;
        let half = width / 2;
        let buttons = [
            Rect::new(x, button_y, third, button_height),
            Rect::new(x.saturating_add(third), button_y, third, button_height),
            Rect::new(
                x.saturating_add(third * 2),
                button_y,
                width - third * 2,
                button_height,
            ),
            Rect::new(x, option_y, half, option_height),
            Rect::new(
                x.saturating_add(half),
                option_y,
                width - half,
                option_height,
            ),
        ];
        Some(Self {
            panel,
            buttons,
            input_height,
        })
    }

    fn hit(self, x: f64, y: f64) -> Option<usize> {
        self.buttons
            .iter()
            .position(|rect| rect.contains_point(x, y))
    }
}

impl AppState {
    pub(crate) fn search_open(&self) -> bool {
        self.history_search.is_some()
    }

    pub(super) fn search_layout(&self) -> Option<SearchLayout> {
        SearchLayout::new(self.active_pane_inner_rect()?, self.scale)
    }

    pub(super) fn toggle_search(&mut self) {
        if self.search_open() {
            self.close_search();
            return;
        }
        self.overlays.close_all();
        self.active_tab_mut().clear_selection();
        self.history_search = Some(SearchState::default());
        self.mark_search_dirty();
    }

    pub(super) fn close_search(&mut self) {
        if self.history_search.take().is_some() {
            self.mark_search_dirty();
        }
    }

    pub(super) fn invalidate_search(&mut self) {
        if let Some(state) = self.history_search.as_mut() {
            state.invalidate();
            self.mark_search_dirty();
        }
    }

    fn mark_search_dirty(&mut self) {
        let tab = self.active_tab_mut();
        let pane = tab.layout.active();
        tab.mark_dirty(pane);
        self.dirty = true;
    }

    pub(crate) fn search_append(&mut self, text: &str) {
        if self
            .history_search
            .as_mut()
            .is_some_and(|state| state.append(text))
        {
            self.mark_search_dirty();
        }
    }

    fn navigate_search(&mut self, direction: SearchDirection) -> Result<(), WindowError> {
        let active = self.active;
        let Some(search) = self.history_search.as_mut() else {
            return Ok(());
        };
        let tab = &self.tabs[active];
        let offset = search.navigate(tab.active_session()?.pane().screen(), direction);
        if let Some(offset) = offset {
            let tab = self.active_tab_mut();
            let pane = tab.layout.active();
            tab.set_scroll_offset(pane, offset);
            tab.wheel_remainders.remove(&pane);
        }
        self.mark_search_dirty();
        self.touch_activity();
        Ok(())
    }

    fn toggle_search_option(&mut self, option: SearchOption) -> Result<(), WindowError> {
        let Some(search) = self.history_search.as_mut() else {
            return Ok(());
        };
        search.toggle(option);
        if search.query().is_empty() {
            self.mark_search_dirty();
        } else {
            self.navigate_search(SearchDirection::Older)?;
        }
        Ok(())
    }

    pub(crate) fn handle_search_key(
        &mut self,
        key: &Key,
        text: Option<&str>,
        mods: ModifiersState,
    ) -> Result<(), WindowError> {
        if mods.control_key() || mods.alt_key() || mods.super_key() {
            if let Key::Character(value) = key
                && !mods.super_key()
            {
                if mods.control_key() && !mods.alt_key() {
                    if mods.shift_key() && value.eq_ignore_ascii_case("f") {
                        self.close_search();
                    } else if !mods.shift_key()
                        && value.eq_ignore_ascii_case("u")
                        && self
                            .history_search
                            .as_mut()
                            .is_some_and(SearchState::clear_query)
                    {
                        self.mark_search_dirty();
                    }
                } else if mods.alt_key() && !mods.control_key() && !mods.shift_key() {
                    if value.eq_ignore_ascii_case("c") {
                        self.toggle_search_option(SearchOption::CaseSensitive)?;
                    } else if value.eq_ignore_ascii_case("w") {
                        self.toggle_search_option(SearchOption::WholeWord)?;
                    }
                }
            }
            return Ok(());
        }
        match key {
            Key::Named(NamedKey::Escape) => self.close_search(),
            Key::Named(NamedKey::Enter) if mods.shift_key() => {
                self.navigate_search(SearchDirection::Newer)?;
            }
            Key::Named(NamedKey::F3) if mods.shift_key() => {
                self.navigate_search(SearchDirection::Older)?;
            }
            Key::Named(NamedKey::Enter | NamedKey::ArrowUp) => {
                self.navigate_search(SearchDirection::Older)?;
            }
            Key::Named(NamedKey::ArrowDown | NamedKey::F3) => {
                self.navigate_search(SearchDirection::Newer)?;
            }
            Key::Named(NamedKey::Backspace) => {
                if self
                    .history_search
                    .as_mut()
                    .is_some_and(SearchState::backspace)
                {
                    self.mark_search_dirty();
                }
            }
            Key::Named(NamedKey::Space) => self.search_append(" "),
            Key::Character(value) => self.search_append(text.unwrap_or(value.as_str())),
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn handle_search_mouse(
        &mut self,
        button: MouseButton,
        state: ElementState,
    ) -> Result<(), WindowError> {
        if button == MouseButton::Left && state == ElementState::Pressed {
            match self
                .search_layout()
                .and_then(|layout| layout.hit(self.cursor.x, self.cursor.y))
            {
                Some(0) => self.navigate_search(SearchDirection::Older)?,
                Some(1) => self.navigate_search(SearchDirection::Newer)?,
                Some(2) => self.close_search(),
                Some(3) => self.toggle_search_option(SearchOption::CaseSensitive)?,
                Some(4) => self.toggle_search_option(SearchOption::WholeWord)?,
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_buttons_fit_pane_and_have_distinct_hits() {
        let pane = Rect::new(20, 15, 101, 80);
        let layout = SearchLayout::new(pane, 2.0).unwrap();
        assert_eq!(layout.panel.x, pane.x);
        assert_eq!(layout.panel.width, pane.width);
        assert_eq!(layout.panel.height, pane.height);
        for (index, rect) in layout.buttons.iter().enumerate() {
            assert_eq!(
                layout.hit(f64::from(rect.x), f64::from(rect.y)),
                Some(index)
            );
        }
        assert_eq!(layout.hit(20.0, 15.0), None);
        assert!(SearchLayout::new(Rect::new(0, 0, 0, 0), 1.0).is_none());
    }
    #[test]
    fn search_options_fit_small_panes() {
        let pane = Rect::new(10, 20, 3, 3);
        let layout = SearchLayout::new(pane, 1.0).unwrap();
        assert_eq!(layout.input_height, 1);
        for (index, rect) in layout.buttons.iter().enumerate() {
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.x + rect.width <= pane.x + pane.width);
            assert!(rect.y + rect.height <= pane.y + pane.height);
            assert_eq!(
                layout.hit(f64::from(rect.x), f64::from(rect.y)),
                Some(index)
            );
        }
        assert!(SearchLayout::new(Rect::new(0, 0, 2, 2), 1.0).is_none());
    }
}
