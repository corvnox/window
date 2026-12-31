// SPDX-License-Identifier: GPL-3.0-or-later

//! Search panel mouse button routing.

use winit::event::{ElementState, MouseButton};

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::ui::search::{SearchDirection, SearchOption};

impl AppState {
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
