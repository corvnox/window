// SPDX-License-Identifier: GPL-3.0-or-later

//! Declarative plugin surface model types.

/// Surface location supported by declarative plugins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceKind {
    /// Status bar module surface.
    Status,
    /// Sidebar surface.
    Sidebar,
    /// Overlay surface.
    Overlay,
}

impl SurfaceKind {
    /// Parses a config surface token.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "status" => Some(Self::Status),
            "sidebar" => Some(Self::Sidebar),
            "overlay" => Some(Self::Overlay),
            _ => None,
        }
    }

    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::Sidebar => "sidebar",
            Self::Overlay => "overlay",
        }
    }
}

/// Host-provided capability granted to a declarative widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WidgetCapability {
    /// Static sanitized label only.
    Label,
    /// Invoke a host action by CamelCase name (host validates).
    Action,
}

/// One declarative widget entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceWidget {
    /// Sanitized widget id.
    pub id: String,
    /// Sanitized bounded label.
    pub label: String,
    /// Optional host action name to invoke (declarative, not a callback).
    pub action: Option<String>,
    /// Granted capability.
    pub capability: WidgetCapability,
}

/// One declarative surface instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginSurface {
    /// Plugin id.
    pub plugin: String,
    /// Target surface kind.
    pub kind: SurfaceKind,
    /// Bounded widgets.
    pub widgets: Vec<SurfaceWidget>,
}
