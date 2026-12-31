// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu actions and terminal mouse-reporting checks.

use corvnox_kernel::MouseMode;
use corvnox_types::CellPos;

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::input::Action;
use crate::ui::ContextMenuAction;

impl AppState {
    pub(crate) fn run_context_menu_action(
        &mut self,
        action: ContextMenuAction,
    ) -> Result<(), WindowError> {
        match action {
            ContextMenuAction::Copy => self.apply_action(Action::CopyScreen)?,
            ContextMenuAction::Paste => self.apply_action(Action::PasteClipboard)?,
            ContextMenuAction::SelectScreen => self.select_screen()?,
            ContextMenuAction::FindHistory => self.apply_action(Action::FindHistory)?,
            ContextMenuAction::OpenLink => self.apply_action(Action::OpenLink)?,
            ContextMenuAction::CopyLink => self.apply_action(Action::CopyLink)?,
        }
        self.touch_activity();
        Ok(())
    }

    fn select_screen(&mut self) -> Result<(), WindowError> {
        self.cancel_scrollbar_drag();
        let (rows, cols) = {
            let tab = self.active_tab();
            let active = tab.layout.active();
            let session = tab
                .sessions
                .get(&active)
                .ok_or_else(|| WindowError::Session(format!("missing pane {active}")))?;
            let size = session.pane().screen().size();
            (size.rows, size.cols)
        };
        if rows == 0 || cols == 0 {
            self.active_tab_mut().clear_selection();
            self.dirty = true;
            return Ok(());
        }
        {
            let tab = self.active_tab_mut();
            let active = tab.layout.active();
            tab.selection_pane = active;
            tab.selection.begin(CellPos::new(0, 0));
            tab.selection
                .update(CellPos::new(rows.saturating_sub(1), cols.saturating_sub(1)));
            tab.selection.finish();
            tab.mark_dirty(active);
        }
        self.dirty = true;
        self.touch_activity();
        if self.config.clipboard.copy_on_select
            && let Err(error) = self.copy_screen()
        {
            eprintln!("window: copy-on-select failed: {error}");
        }
        Ok(())
    }

    pub(crate) fn active_mouse_reporting(&self) -> bool {
        let tab = self.active_tab();
        let active = tab.layout.active();
        tab.sessions.get(&active).is_some_and(|session| {
            !matches!(
                session.pane().terminal().modes().mouse_mode(),
                MouseMode::Off
            )
        })
    }
}
