// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure command palette model: catalog, filtering, wrap navigation and selection.
//!
//! [`COMMANDS`] covers every [`Action`] once with an English label, CamelCase
//! action name and default shortcut; matching is case-insensitive substring
//! search over label and name in catalog order (empty queries match all).

use crate::input::Action;

/// Maximum number of characters accepted in a palette query.
pub const MAX_QUERY_CHARS: usize = 64;

/// One selectable command palette entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    /// Action dispatched when the command is chosen.
    pub action: Action,
    /// Short English label shown in the palette.
    pub label: &'static str,
    /// CamelCase action name, searched alongside the label.
    pub name: &'static str,
    /// Default key binding for display, matching `input::shortcuts`.
    pub shortcut: &'static str,
}

impl Command {
    /// Whether `query` matches the label or action name (trimmed, case-insensitive
    /// substring; empty queries match everything).
    #[must_use]
    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty()
            || self.label.to_lowercase().contains(&query)
            || self.name.to_lowercase().contains(&query)
    }
}

macro_rules! commands {
    ($($action:ident: $label:literal, $name:literal, $shortcut:literal;)+) => {
        [$(Command {
            action: Action::$action,
            label: $label,
            name: $name,
            shortcut: $shortcut,
        }),+]
    };
}

/// Palette catalog in stable display order: every [`Action`] variant once.
pub const COMMANDS: [Command; 26] = commands! {
    Quit: "Quit", "Quit", "Ctrl+Shift+Q";
    NewTab: "New Tab", "NewTab", "Ctrl+Shift+T";
    CloseTab: "Close Tab", "CloseTab", "Ctrl+Shift+W";
    NextTab: "Next Tab", "NextTab", "Ctrl+Tab";
    PreviousTab: "Previous Tab", "PreviousTab", "Ctrl+Shift+Tab";
    CopyScreen: "Copy Screen", "CopyScreen", "Ctrl+Shift+C";
    FindHistory: "Find History", "FindHistory", "Ctrl+Shift+F";
    PasteClipboard: "Paste", "PasteClipboard", "Ctrl+Shift+V";
    ToggleFullscreen: "Toggle Fullscreen", "ToggleFullscreen", "F11";
    ZoomIn: "Zoom In", "ZoomIn", "Ctrl+Shift+=";
    ZoomOut: "Zoom Out", "ZoomOut", "Ctrl+Shift+-";
    ZoomReset: "Zoom Reset", "ZoomReset", "Ctrl+Shift+0";
    SplitVertical: "Split Vertical", "SplitVertical", "Ctrl+Shift+D";
    SplitHorizontal: "Split Horizontal", "SplitHorizontal", "Ctrl+Shift+E";
    ClosePane: "Close Pane", "ClosePane", "Ctrl+Shift+X";
    FocusNextPane: "Focus Next Pane", "FocusNextPane", "Ctrl+Shift+]";
    FocusPreviousPane: "Focus Previous Pane", "FocusPreviousPane", "Ctrl+Shift+[";
    TogglePalette: "Toggle Command Palette", "TogglePalette", "Ctrl+Shift+P";
    OpenSettings: "Open Settings", "OpenSettings", "Ctrl+Shift+,";
    NextSkin: "Next Interface Skin", "NextSkin", "Ctrl+Alt+]";
    PreviousSkin: "Previous Interface Skin", "PreviousSkin", "Ctrl+Alt+[";
    ToggleTitlebar: "Modules: Titlebar", "ToggleTitlebar", "Ctrl+Alt+H";
    ToggleTabBar: "Modules: Tab bar", "ToggleTabBar", "Ctrl+Alt+T";
    ToggleMenuBar: "Modules: Menu bar", "ToggleMenuBar", "Ctrl+Alt+M";
    ToggleStatusBar: "Modules: Status bar", "ToggleStatusBar", "Ctrl+Alt+S";
    ToggleSidebar: "Modules: Sidebar", "ToggleSidebar", "Ctrl+Alt+B";
};

/// Command palette visibility, query text and selected row.
///
/// Opening and closing reset the query and selection; input is routed only
/// while [`PaletteState::is_open`] is true.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaletteState {
    /// Whether the palette is visible.
    pub open: bool,
    /// Current query text, capped at [`MAX_QUERY_CHARS`] by `insert_char`.
    pub query: String,
    /// Selected row within the filtered list; clamped when read.
    pub selected: usize,
}

impl PaletteState {
    /// Creates a closed palette with an empty query and selection at zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the palette with a fresh query and the first row selected.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
    }

    /// Closes the palette and discards the query and selection.
    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
        self.selected = 0;
    }

    /// Toggles visibility, resetting the query and selection either way.
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.query.clear();
        self.selected = 0;
    }

    /// Whether the palette is currently visible.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Appends `ch` (ignoring control characters), caps the query at
    /// [`MAX_QUERY_CHARS`] characters and selects the first match.
    pub fn insert_char(&mut self, ch: char) {
        if ch.is_control() || self.query.chars().count() >= MAX_QUERY_CHARS {
            return;
        }
        self.query.push(ch);
        self.selected = 0;
    }

    /// Removes the last query character and selects the first match.
    pub fn backspace(&mut self) {
        if self.query.pop().is_some() {
            self.selected = 0;
        }
    }

    /// Clears the query and selects the first row of the full catalog.
    pub fn clear_query(&mut self) {
        self.query.clear();
        self.selected = 0;
    }

    /// Moves the selection to the next match, wrapping to the first.
    pub fn move_next(&mut self) {
        let len = self.filtered().len().max(1);
        self.selected = (self.selected_index() + 1) % len;
    }

    /// Moves the selection to the previous match, wrapping to the last.
    pub fn move_previous(&mut self) {
        let len = self.filtered().len().max(1);
        self.selected = (self.selected_index() + len - 1) % len;
    }

    /// Selected row clamped to the filtered results, or zero when empty.
    #[must_use]
    pub fn selected_index(&self) -> usize {
        self.selected.min(self.filtered().len().saturating_sub(1))
    }

    /// Commands matching the current query, in catalog order.
    #[must_use]
    pub fn filtered(&self) -> Vec<Command> {
        COMMANDS
            .iter()
            .copied()
            .filter(|c| self.matches(c))
            .collect()
    }

    /// Whether `command` matches the current (bounded) query.
    #[must_use]
    pub fn matches(&self, command: &Command) -> bool {
        command.matches(self.effective_query())
    }

    /// Command at the clamped selection, or `None` when nothing matches.
    #[must_use]
    pub fn selected_command(&self) -> Option<Command> {
        self.filtered().get(self.selected_index()).copied()
    }

    /// Action of the selected command, or `None` when nothing matches.
    #[must_use]
    pub fn selected_action(&self) -> Option<Action> {
        self.selected_command().map(|command| command.action)
    }

    fn effective_query(&self) -> &str {
        match self.query.char_indices().nth(MAX_QUERY_CHARS) {
            Some((end, _)) => &self.query[..end],
            None => &self.query,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_ACTIONS: [Action; 26] = [
        Action::Quit,
        Action::NewTab,
        Action::CloseTab,
        Action::NextTab,
        Action::PreviousTab,
        Action::CopyScreen,
        Action::FindHistory,
        Action::PasteClipboard,
        Action::ToggleFullscreen,
        Action::ZoomIn,
        Action::ZoomOut,
        Action::ZoomReset,
        Action::SplitVertical,
        Action::SplitHorizontal,
        Action::ClosePane,
        Action::FocusNextPane,
        Action::FocusPreviousPane,
        Action::TogglePalette,
        Action::OpenSettings,
        Action::NextSkin,
        Action::PreviousSkin,
        Action::ToggleTitlebar,
        Action::ToggleTabBar,
        Action::ToggleMenuBar,
        Action::ToggleStatusBar,
        Action::ToggleSidebar,
    ];

    fn opened() -> PaletteState {
        let mut state = PaletteState::default();
        state.open();
        state
    }

    fn type_query(state: &mut PaletteState, text: &str) {
        for ch in text.chars() {
            state.insert_char(ch);
        }
    }

    fn labels(state: &PaletteState) -> Vec<&'static str> {
        state.filtered().iter().map(|c| c.label).collect()
    }

    #[test]
    fn open_close_toggle_and_reset() {
        let mut state = PaletteState::new();
        assert!(!state.is_open());
        state.open();
        assert!(state.is_open());
        type_query(&mut state, "tab");
        assert!(!state.query.is_empty());
        state.close();
        assert!(!state.is_open());
        assert!(state.query.is_empty());
        assert_eq!(state.selected, 0);
        state.toggle();
        assert!(state.is_open());
        assert_eq!(state.filtered().len(), COMMANDS.len());
        state.toggle();
        assert!(!state.is_open());
    }

    #[test]
    fn typing_filters_by_label_and_action_name() {
        let mut state = opened();
        type_query(&mut state, "tab");
        assert_eq!(
            labels(&state),
            [
                "New Tab",
                "Close Tab",
                "Next Tab",
                "Previous Tab",
                "Modules: Tab bar"
            ]
        );
        assert_eq!(state.selected_action(), Some(Action::NewTab));
        state.clear_query();
        type_query(&mut state, "SCREEN");
        assert_eq!(labels(&state), ["Copy Screen", "Toggle Fullscreen"]);
        state.clear_query();
        type_query(&mut state, "clipboard");
        assert_eq!(labels(&state), ["Paste"]);
        state.clear_query();
        type_query(&mut state, "focusprevious");
        assert_eq!(state.selected_action(), Some(Action::FocusPreviousPane));
        state.clear_query();
        type_query(&mut state, "oom in");
        assert_eq!(labels(&state), ["Zoom In"]);
        state.clear_query();
        type_query(&mut state, "  split  ");
        assert_eq!(labels(&state), ["Split Vertical", "Split Horizontal"]);
    }

    #[test]
    fn empty_and_no_match_queries() {
        let mut state = opened();
        assert_eq!(state.filtered().len(), COMMANDS.len());
        type_query(&mut state, "   ");
        assert_eq!(state.filtered().len(), COMMANDS.len());
        state.clear_query();
        type_query(&mut state, "no-such-command");
        assert!(state.filtered().is_empty());
        assert!(state.selected_action().is_none());
        assert_eq!(state.selected_index(), 0);
        state.move_next();
        state.move_previous();
        assert_eq!(state.selected, 0);
        assert!(state.selected_action().is_none());
    }

    #[test]
    fn backspace_clear_and_query_bounds() {
        let mut state = opened();
        type_query(&mut state, "ab\u{7f}\n");
        assert_eq!(state.query, "ab");
        state.backspace();
        assert_eq!(state.query, "a");
        state.backspace();
        state.backspace();
        assert!(state.query.is_empty());
        state.selected = 5;
        state.clear_query();
        assert_eq!(state.selected, 0);
        type_query(&mut state, &"é".repeat(MAX_QUERY_CHARS + 10));
        assert_eq!(state.query.chars().count(), MAX_QUERY_CHARS);
        state.backspace();
        assert_eq!(state.query.chars().count(), MAX_QUERY_CHARS - 1);
        state.query = "a".repeat(MAX_QUERY_CHARS + 20);
        state.selected = 99;
        assert!(state.filtered().is_empty());
        assert_eq!(state.selected_index(), 0);
        assert_eq!(state.selected_action(), None);
        assert!(!state.matches(&COMMANDS[0]));
    }

    #[test]
    fn navigation_wraps_and_selection_clamps() {
        let mut state = opened();
        assert_eq!(state.selected_index(), 0);
        let last = COMMANDS.len() - 1;
        state.move_previous();
        assert_eq!(state.selected, last);
        state.move_next();
        assert_eq!(state.selected, 0);
        state.selected = last;
        state.move_next();
        assert_eq!(state.selected, 0);

        type_query(&mut state, "zoom");
        assert_eq!(labels(&state), ["Zoom In", "Zoom Out", "Zoom Reset"]);
        assert_eq!(state.selected, 0);
        state.move_next();
        assert_eq!(state.selected, 1);
        state.move_next();
        assert_eq!(state.selected, 2);
        state.move_next();
        assert_eq!(state.selected, 0);
        state.move_previous();
        assert_eq!(state.selected, 2);

        state.selected = 999;
        assert_eq!(state.selected_index(), 2);
        assert_eq!(state.selected_action(), Some(Action::ZoomReset));
        state.move_next();
        assert_eq!(state.selected, 0);
        state.selected = usize::MAX;
        assert_eq!(state.selected_index(), 2);
        assert_eq!(state.selected_action(), Some(Action::ZoomReset));
    }

    #[test]
    fn every_catalog_command_maps_to_its_action() {
        assert_eq!(COMMANDS.len(), ALL_ACTIONS.len());
        for (index, expected) in ALL_ACTIONS.into_iter().enumerate() {
            assert_eq!(COMMANDS[index].action, expected);
            let mut state = opened();
            state.selected = index;
            assert_eq!(state.selected_command(), Some(COMMANDS[index]));
            assert_eq!(state.selected_action(), Some(expected));
            assert_eq!(state.selected_index(), index);
            for query in [
                COMMANDS[index].label.to_lowercase(),
                COMMANDS[index].name.to_lowercase(),
            ] {
                state.query = query;
                state.selected = 0;
                assert!(
                    state.filtered().contains(&COMMANDS[index]),
                    "{}",
                    COMMANDS[index].name
                );
                assert_eq!(state.selected_action(), Some(expected));
            }
        }
        for (index, command) in COMMANDS.iter().enumerate() {
            assert!(!COMMANDS[..index].iter().any(|c| c.action == command.action));
            assert_eq!(command.action, ALL_ACTIONS[index]);
            assert!(command.matches(&command.label.to_lowercase()));
            assert!(command.matches(command.name));
            assert!(!command.matches("definitely-not-a-command"));
        }
    }
}
