// SPDX-License-Identifier: GPL-3.0-or-later

//! GPU presentation: software-rendered terminal pixels uploaded to a wgpu surface.

mod presenter;

pub use presenter::{FrameView, GpuPresenter, ViewId};
