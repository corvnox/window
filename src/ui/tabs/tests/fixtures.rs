// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::{SkinDefinition, SkinId};

use crate::config::TabsConfig;
use crate::panes::Rect;

use super::super::TabBarLayoutSpec;

pub(super) fn kitty_spec(
    bar: Rect,
    count: usize,
    tabs: TabsConfig,
    skin_close: bool,
) -> TabBarLayoutSpec {
    let mut skin = SkinDefinition::from(SkinId::Kitty);
    skin.tabs.show_close = skin_close;
    TabBarLayoutSpec {
        bar,
        count,
        active: 0,
        max_tab_width: 180,
        tabs,
        tab_spec: skin.tabs,
        indicator_override: None,
        scale: 1.0,
        font_height: 16,
    }
}
