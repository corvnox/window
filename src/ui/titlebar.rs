// SPDX-License-Identifier: GPL-3.0-or-later

//! Hit-testing geometry for the client-side titlebar strip, driven by skins.

use corvnox_skins::{
    SkinDefinition, SkinId, button_rects, titlebar_drag_rect, titlebar_title_rect,
};

use crate::panes::Rect;

/// Interactive button drawn on the custom titlebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitlebarButton {
    /// Minimize the window.
    Minimize,
    /// Toggle maximize/restore.
    Maximize,
    /// Close the window.
    Close,
}

impl TitlebarButton {
    /// Buttons in canonical order.
    pub const ALL: [Self; 3] = [Self::Minimize, Self::Maximize, Self::Close];

    /// Accessible name for the button.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Minimize => "Minimize",
            Self::Maximize => "Maximize",
            Self::Close => "Close",
        }
    }

    /// ASCII icon rendered with the bitmap UI font.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Minimize => "_",
            Self::Maximize => "[]",
            Self::Close => "X",
        }
    }

    fn from_skin(button: corvnox_skins::TitlebarButton) -> Self {
        match button {
            corvnox_skins::TitlebarButton::Minimize => Self::Minimize,
            corvnox_skins::TitlebarButton::Maximize => Self::Maximize,
            corvnox_skins::TitlebarButton::Close => Self::Close,
        }
    }
}

/// Result of hit-testing a point inside the custom titlebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitlebarHit {
    /// Point is on the draggable title area.
    Drag,
    /// Point is on a window control button.
    Button(TitlebarButton),
    /// Point is outside the titlebar strip.
    Outside,
}

/// Physical-pixel geometry of the custom titlebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitlebarGeometry {
    rect: Rect,
    buttons: [(TitlebarButton, Rect); 3],
    title: Rect,
    drag: Rect,
}

impl TitlebarGeometry {
    /// Builds legacy right-aligned glyph geometry for a window width and
    /// physical titlebar height (kept for compatibility and tests).
    ///
    /// Returns `None` when the titlebar is hidden (zero height/width).
    #[must_use]
    pub fn new(window_width: u32, titlebar_height: u32) -> Option<Self> {
        if window_width == 0 || titlebar_height == 0 {
            return None;
        }
        let button_width = titlebar_height.min(window_width / 3).max(1);
        let button_rect = |button: TitlebarButton| {
            let from_right: u32 = match button {
                TitlebarButton::Close => 0,
                TitlebarButton::Maximize => 1,
                TitlebarButton::Minimize => 2,
            };
            let right = window_width.saturating_sub(from_right.saturating_mul(button_width));
            let x = right.saturating_sub(button_width);
            Rect::new(x, 0, right.saturating_sub(x), titlebar_height)
        };
        let buttons = TitlebarButton::ALL.map(|button| (button, button_rect(button)));
        let buttons_width = button_width
            .saturating_mul(TitlebarButton::ALL.len() as u32)
            .min(window_width);
        let title = Rect::new(
            0,
            0,
            window_width.saturating_sub(buttons_width),
            titlebar_height,
        );
        Some(Self {
            rect: Rect::new(0, 0, window_width, titlebar_height),
            buttons,
            title,
            drag: title,
        })
    }

    /// Builds geometry for a built-in skin at `y` offset (menu bar above) and
    /// DPI `scale`, with controls placed on the skin's configured side.
    #[must_use]
    pub fn from_skin(
        window_width: u32,
        titlebar_height: u32,
        y: u32,
        skin: SkinId,
        scale: f64,
    ) -> Option<Self> {
        Self::from_definition(
            window_width,
            titlebar_height,
            y,
            &SkinDefinition::from(skin),
            scale,
        )
    }

    /// Builds geometry for a built-in or custom [`SkinDefinition`] at `y`
    /// offset (menu bar above) and DPI `scale`.
    ///
    /// Uses the definition's titlebar controls and shared `corvnox_skins`
    /// button/region layout helpers.
    #[must_use]
    pub fn from_definition(
        window_width: u32,
        titlebar_height: u32,
        y: u32,
        definition: &SkinDefinition,
        scale: f64,
    ) -> Option<Self> {
        if window_width == 0 || titlebar_height == 0 {
            return None;
        }
        let controls = definition.titlebar.controls;
        let mut buttons = [(TitlebarButton::Minimize, Rect::new(0, y, 0, 0)); 3];
        for (slot, (button, rect)) in
            buttons
                .iter_mut()
                .zip(button_rects(window_width, titlebar_height, controls, scale))
        {
            *slot = (
                TitlebarButton::from_skin(button),
                Rect::new(rect.x, rect.y.saturating_add(y), rect.width, rect.height),
            );
        }
        let title = titlebar_title_rect(window_width, titlebar_height, controls, scale);
        let drag = titlebar_drag_rect(window_width, titlebar_height, controls, scale);
        Some(Self {
            rect: Rect::new(0, y, window_width, titlebar_height),
            buttons,
            title: Rect::new(
                title.x,
                title.y.saturating_add(y),
                title.width,
                title.height,
            ),
            drag: Rect::new(drag.x, drag.y.saturating_add(y), drag.width, drag.height),
        })
    }

    /// Full titlebar strip rectangle.
    #[must_use]
    pub const fn rect(&self) -> Rect {
        self.rect
    }

    /// Rectangle of one window control button.
    #[must_use]
    pub fn button_rect(&self, button: TitlebarButton) -> Rect {
        self.buttons
            .iter()
            .find(|(candidate, _)| *candidate == button)
            .map(|(_, rect)| *rect)
            .unwrap_or(Rect::new(self.rect.x, self.rect.y, 0, 0))
    }

    /// Every button with its rectangle.
    #[must_use]
    pub const fn buttons(&self) -> [(TitlebarButton, Rect); 3] {
        self.buttons
    }

    /// Title text area.
    #[must_use]
    pub const fn title_rect(&self) -> Rect {
        self.title
    }

    /// Draggable area (in addition to the title rect).
    #[must_use]
    pub const fn drag_rect(&self) -> Rect {
        self.drag
    }

    /// Whether the titlebar covers window point `(x, y)`.
    #[must_use]
    pub fn contains(&self, x: f64, y: f64) -> bool {
        self.rect.contains_point(x, y)
    }

    /// Hit-tests window point `(x, y)`.
    #[must_use]
    pub fn hit(&self, x: f64, y: f64) -> TitlebarHit {
        if !self.rect.contains_point(x, y) {
            return TitlebarHit::Outside;
        }
        for (button, rect) in self.buttons {
            if rect.contains_point(x, y) {
                return TitlebarHit::Button(button);
            }
        }
        TitlebarHit::Drag
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_rejects_hidden_bar_and_clamps_buttons() {
        assert_eq!(TitlebarGeometry::new(0, 32), None);
        assert_eq!(TitlebarGeometry::new(800, 0), None);
        let narrow = TitlebarGeometry::new(2, 32).expect("narrow geometry");
        assert_eq!(narrow.button_rect(TitlebarButton::Minimize).width, 0);
        let geometry = TitlebarGeometry::new(800, 32).expect("geometry");
        assert_eq!(geometry.button_rect(TitlebarButton::Close).x, 768);
        assert_eq!(geometry.button_rect(TitlebarButton::Maximize).x, 736);
        assert_eq!(geometry.button_rect(TitlebarButton::Minimize).x, 704);
        assert_eq!(geometry.title_rect().width, 704);
        assert_eq!(geometry.buttons().len(), 3);
        for button in TitlebarButton::ALL {
            assert!(!button.label().is_empty());
            assert!(!button.icon().is_empty());
        }
    }

    #[test]
    fn hit_test_distinguishes_buttons_drag_and_outside() {
        let geometry = TitlebarGeometry::new(800, 32).expect("geometry");
        assert_eq!(geometry.hit(10.0, 10.0), TitlebarHit::Drag);
        assert_eq!(geometry.hit(700.0, 31.9), TitlebarHit::Drag);
        assert_eq!(
            geometry.hit(720.0, 5.0),
            TitlebarHit::Button(TitlebarButton::Minimize)
        );
        assert_eq!(
            geometry.hit(750.0, 20.0),
            TitlebarHit::Button(TitlebarButton::Maximize)
        );
        assert_eq!(
            geometry.hit(768.0, 0.0),
            TitlebarHit::Button(TitlebarButton::Close)
        );
        assert_eq!(geometry.hit(10.0, 32.0), TitlebarHit::Outside);
        assert_eq!(geometry.hit(-1.0, 10.0), TitlebarHit::Outside);
        assert_eq!(geometry.hit(f64::NAN, 10.0), TitlebarHit::Outside);
        assert!(!geometry.contains(10.0, 40.0));
        assert!(geometry.contains(10.0, 10.0));
    }

    #[test]
    fn tiny_windows_never_overflow_button_rects() {
        let geometry = TitlebarGeometry::new(3, 32).expect("geometry");
        for button in TitlebarButton::ALL {
            let rect = geometry.button_rect(button);
            assert!(rect.x.saturating_add(rect.width) <= 3);
        }
        let skin =
            TitlebarGeometry::from_skin(3, 32, 0, SkinId::PowerShell, 1.0).expect("skin geometry");
        for button in TitlebarButton::ALL {
            let rect = skin.button_rect(button);
            assert!(rect.x.saturating_add(rect.width) <= 3);
        }
    }

    #[test]
    fn skin_geometry_places_macos_controls_left_and_offsets_menu_bar() {
        let macos = TitlebarGeometry::from_skin(800, 28, 24, SkinId::MacOsTerminal, 1.0)
            .expect("macos geometry");
        let close = macos.button_rect(TitlebarButton::Close);
        assert!(close.x < 100);
        assert_eq!(close.y, 24 + (28 - close.height) / 2);
        assert!(macos.title_rect().width > 0);
        assert_eq!(macos.rect().y, 24);
        assert_eq!(
            macos.hit(f64::from(close.x) + 1.0, f64::from(close.y) + 1.0),
            TitlebarHit::Button(TitlebarButton::Close)
        );
        let kitty =
            TitlebarGeometry::from_skin(800, 32, 0, SkinId::Kitty, 1.0).expect("kitty geometry");
        assert!(kitty.button_rect(TitlebarButton::Close).x > 700);
    }

    #[test]
    fn custom_definition_geometry_uses_its_controls() {
        let mut definition = SkinDefinition::from(SkinId::Kitty);
        definition.name = String::from("aurora");
        definition.titlebar.height = 40;
        definition.titlebar.controls.side = "left".parse().expect("left");
        definition.titlebar.controls.style = "dots".parse().expect("dots");
        let geometry =
            TitlebarGeometry::from_definition(800, 40, 0, &definition, 1.0).expect("geometry");
        assert!(geometry.button_rect(TitlebarButton::Close).x < 100);
        assert_eq!(geometry.rect().height, 40);
    }
}
