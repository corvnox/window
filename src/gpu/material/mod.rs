// SPDX-License-Identifier: GPL-3.0-or-later

//! Window material resolution state, configuration mapping and one-shot logs.
//!
//! Platform capabilities come from `corvnox_platform::window_material`.
//! Linux compositors own backdrop blur and expose no portable reduced
//! transparency signal, so reduced transparency is honoured only where the
//! platform probe reports it (currently Windows/macOS adapters; Linux always
//! reports `false`). Unsupported materials fall back to the configured policy
//! instead of failing window creation.

mod log;
mod policy;
mod state;

pub use log::MaterialLog;
pub(crate) use policy::{effective_background_opacity, effective_global_opacity};
pub use policy::{glass_for_config, material_request, window_needs_transparency};
pub use state::MaterialState;
