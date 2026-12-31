// SPDX-License-Identifier: GPL-3.0-or-later

//! Copy-mode toggle, key handling and selection copy.

use corvnox_types::CellPos;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::ui::Selection;
use crate::workspace::copy_mode::{CopyKey, CopyOutcome, CopySelection};

impl AppState {
    pub(super) fn ws_toggle_copy_mode(&mut self) -> Result<(), WindowError> {
        if !self.config.copy_mode.enabled {
            return Ok(());
        }
        if self.workspace.copy_mode.is_active() {
            self.workspace.copy_mode.exit();
        } else {
            let size = self.active_tab().active_session()?.pane().screen().size();
            self.workspace
                .copy_mode
                .enter(size.cols as u16, size.rows as u16);
            self.active_tab_mut().clear_selection();
        }
        self.dirty = true;
        self.touch_activity();
        Ok(())
    }

    pub(crate) fn handle_copy_mode_key(
        &mut self,
        key: &Key,
        mods: ModifiersState,
    ) -> Result<bool, WindowError> {
        if !self.workspace.copy_mode.is_active() {
            return Ok(false);
        }
        let Some(copy_key) = copy_key(key, mods) else {
            return Ok(true);
        };
        let page = self.config.copy_mode.page_lines.min(u16::MAX as u32) as u16;
        match self.workspace.copy_mode.handle(copy_key, page) {
            CopyOutcome::Handled => {}
            CopyOutcome::Exit => self.dirty = true,
            CopyOutcome::Copy(selection) => self.ws_apply_copy_selection(selection)?,
        }
        Ok(true)
    }

    fn ws_apply_copy_selection(&mut self, selection: CopySelection) -> Result<(), WindowError> {
        let mut selected = Selection::new();
        selected.begin(CellPos::new(
            usize::from(selection.start.row),
            usize::from(selection.start.col),
        ));
        selected.update(CellPos::new(
            usize::from(selection.end.row),
            usize::from(selection.end.col),
        ));
        selected.finish();
        let tab = self.active_tab_mut();
        let pane = tab.layout.active();
        tab.selection_pane = pane;
        tab.selection = selected;
        tab.mark_dirty(pane);
        self.copy_screen()?;
        self.ws_notify("copied selection from copy mode");
        self.dirty = true;
        Ok(())
    }
}

fn copy_key(key: &Key, mods: ModifiersState) -> Option<CopyKey> {
    match key {
        Key::Named(NamedKey::ArrowLeft) => Some(CopyKey::CharLeft),
        Key::Named(NamedKey::ArrowRight) => Some(CopyKey::CharRight),
        Key::Named(NamedKey::ArrowUp) => Some(CopyKey::LineUp),
        Key::Named(NamedKey::ArrowDown) => Some(CopyKey::LineDown),
        Key::Named(NamedKey::PageUp) => Some(CopyKey::PageUp),
        Key::Named(NamedKey::PageDown) => Some(CopyKey::PageDown),
        Key::Named(NamedKey::Home) => Some(CopyKey::LineStart),
        Key::Named(NamedKey::End) => Some(CopyKey::LineEnd),
        Key::Named(NamedKey::Space) => Some(CopyKey::ToggleExtend),
        Key::Named(NamedKey::Enter) => Some(CopyKey::Copy),
        Key::Named(NamedKey::Escape) => Some(CopyKey::Exit),
        Key::Character(value) if mods.control_key() && value.eq_ignore_ascii_case("c") => {
            Some(CopyKey::Copy)
        }
        Key::Character(value) if value.eq_ignore_ascii_case("q") => Some(CopyKey::Exit),
        _ => None,
    }
}
