// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab rename, pin, reorder, detach, quick selector and color actions.

use crate::app::state::AppState;
use crate::workspace::tabs::{move_tab_index, next_manual_color, plan_detach, toggle_pin};

impl AppState {
    pub(super) fn ws_rename_tab(&mut self) {
        if !self.config.tabs.rename_enabled {
            return;
        }
        let title = self.active_tab().title.clone();
        self.workspace.rename.start(&title);
        self.dirty = true;
    }

    pub(super) fn ws_toggle_pin_tab(&mut self) {
        let pinned = self.active_tab().pinned;
        self.active_tab_mut().pinned = toggle_pin(pinned);
        self.dirty = true;
        self.touch_activity();
    }

    pub(super) fn ws_move_tab(&mut self, forward: bool) {
        let count = self.tabs.len();
        if count <= 1 {
            return;
        }
        let from = self.active;
        let to = if forward {
            (from + 1).min(count - 1)
        } else {
            from.saturating_sub(1)
        };
        let pinned: Vec<bool> = self.tabs.iter().map(|tab| tab.pinned).collect();
        let Some(target) =
            move_tab_index(from, to, count, &pinned, self.config.tabs.pin_keep_first)
        else {
            return;
        };
        self.tabs.swap(from, target);
        self.active = target;
        self.refresh_title();
        self.dirty = true;
        self.touch_activity();
    }

    pub(super) fn ws_detach_tab(&mut self) {
        if !self.config.tabs.allow_detach {
            return;
        }
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let Some(exe) = exe.to_str() else {
            return;
        };
        let Some(plan) = plan_detach(exe, self.config_path.as_deref()) else {
            return;
        };
        if !self.config.tabs.detach_spawn {
            self.ws_notify(format!("detach command ready: {}", plan.program));
            return;
        }
        match plan.command().spawn() {
            Ok(_) => {
                if self.tabs.len() > 1 {
                    let _ = self.close_tab();
                }
                self.ws_notify("detached tab opened in new window");
            }
            Err(error) => self.ws_notify(format!("detach failed: {error}")),
        }
    }

    pub(super) fn ws_quick_selector(&mut self) {
        let count = self.tabs.len();
        if count == 0 {
            return;
        }
        self.workspace.quick_tabs.toggle(self.active, count);
        self.dirty = true;
    }

    pub(super) fn ws_next_tab_color(&mut self) {
        if !self.config.tabs.manual_color_enabled {
            return;
        }
        let current = self.active_tab().color_override;
        let base = crate::ui::TabColorOverride::default();
        let option = (current != base).then_some(current);
        let next = next_manual_color(option, true).unwrap_or_default();
        self.active_tab_mut().color_override = next;
        self.dirty = true;
    }
}
