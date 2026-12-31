// SPDX-License-Identifier: GPL-3.0-or-later

//! Search panel keyboard routing.

use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::ui::search::{SearchDirection, SearchOption, SearchState};

impl AppState {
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
}
