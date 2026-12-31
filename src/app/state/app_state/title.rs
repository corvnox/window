// SPDX-License-Identifier: GPL-3.0-or-later

//! Window title derivation and refresh.

use crate::app::state::AppState;

impl AppState {
    pub(crate) fn refresh_title(&self) {
        self.window.set_title(&self.window_title());
    }

    /// Title shown on the window and in the custom titlebar/accessibility tree.
    pub(crate) fn window_title(&self) -> String {
        let tab = self.active_tab();
        window_title_for(
            &self.config.title,
            self.tabs.len(),
            tab.title.as_str(),
            tab.title_from_event,
        )
    }
}

fn window_title_for(
    base: &str,
    tab_count: usize,
    active_title: &str,
    active_title_from_event: bool,
) -> String {
    if tab_count > 1 {
        format!("{base} - {active_title}")
    } else if active_title_from_event {
        active_title.to_owned()
    } else {
        base.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::window_title_for;

    #[test]
    fn window_title_tracks_active_tab_and_single_tab_kernel_title() {
        assert_eq!(window_title_for("Corvnox", 1, "Tab 1", false), "Corvnox");
        assert_eq!(window_title_for("Corvnox", 1, "bash", true), "bash");
        assert_eq!(
            window_title_for("Corvnox", 2, "Tab 2", false),
            "Corvnox - Tab 2"
        );
        assert_eq!(
            window_title_for("Corvnox", 2, "build", true),
            "Corvnox - build"
        );
    }
}
