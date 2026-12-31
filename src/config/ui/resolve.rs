// SPDX-License-Identifier: GPL-3.0-or-later

//! Module resolution and override helpers for [`UiConfig`].

use corvnox_skins::{ModuleId, ModuleSet, SkinId, default_modules};

use super::config::UiConfig;

impl UiConfig {
    /// Resolves the attached modules: built-in/default skin defaults overridden
    /// by explicit configuration entries.
    ///
    /// Custom or unknown names fall back to kitty's defaults here; the app
    /// layer resolves custom skins through [`crate::config::SkinRegistry`] and
    /// applies the same overrides with [`Self::resolved_modules_with_defaults`].
    #[must_use]
    pub fn resolved_modules(&self) -> ModuleSet {
        let skin = self.skin.parse::<SkinId>().unwrap_or_default();
        self.resolved_modules_with_defaults(default_modules(skin))
    }

    /// Applies explicit `[ui.modules]` overrides on top of `defaults`.
    #[must_use]
    pub fn resolved_modules_with_defaults(&self, defaults: ModuleSet) -> ModuleSet {
        let mut set = defaults;
        for (id, value) in self.module_overrides() {
            if let Some(enabled) = value {
                if enabled {
                    set.attach(id);
                } else {
                    set.detach(id);
                }
            }
        }
        set
    }

    /// Whether `module` is attached in the resolved module set.
    #[must_use]
    pub fn module_enabled(&self, module: ModuleId) -> bool {
        self.resolved_modules().contains(module)
    }

    /// Sets an explicit module override.
    pub fn set_module(&mut self, module: ModuleId, enabled: bool) {
        match module {
            ModuleId::Titlebar => self.modules.titlebar = Some(enabled),
            ModuleId::TabBar => self.modules.tab_bar = Some(enabled),
            ModuleId::MenuBar => self.modules.menu_bar = Some(enabled),
            ModuleId::StatusBar => self.modules.status_bar = Some(enabled),
            ModuleId::Sidebar => self.modules.sidebar = Some(enabled),
        }
    }

    /// Toggles a module override and returns its new effective state.
    pub fn toggle_module(&mut self, module: ModuleId) -> bool {
        let next = !self.module_enabled(module);
        self.set_module(module, next);
        next
    }

    fn module_overrides(&self) -> [(ModuleId, Option<bool>); 5] {
        [
            (ModuleId::Titlebar, self.modules.titlebar),
            (ModuleId::TabBar, self.modules.tab_bar),
            (ModuleId::MenuBar, self.modules.menu_bar),
            (ModuleId::StatusBar, self.modules.status_bar),
            (ModuleId::Sidebar, self.modules.sidebar),
        ]
    }
}
