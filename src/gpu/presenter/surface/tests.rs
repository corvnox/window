// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface policy unit tests.

use super::policy::{is_srgb_format, preferred_alpha_mode, select_surface_format};

#[test]
fn alpha_mode_prefers_premultiplied_then_postmultiplied_then_inherit() {
    use wgpu::CompositeAlphaMode as Mode;
    let opaque = Mode::Opaque;
    assert_eq!(
        preferred_alpha_mode(
            &[Mode::Opaque, Mode::PostMultiplied, Mode::PreMultiplied],
            opaque
        ),
        Mode::PreMultiplied
    );
    assert_eq!(
        preferred_alpha_mode(&[Mode::Opaque, Mode::PostMultiplied], opaque),
        Mode::PostMultiplied
    );
    assert_eq!(
        preferred_alpha_mode(&[Mode::Opaque, Mode::Inherit], opaque),
        Mode::Inherit
    );
    assert_eq!(preferred_alpha_mode(&[Mode::Opaque], opaque), Mode::Opaque);
    assert_eq!(preferred_alpha_mode(&[], Mode::Auto), Mode::Auto);
}

#[test]
fn surface_format_prefers_srgb_variants() {
    use wgpu::TextureFormat as Format;
    assert_eq!(
        select_surface_format(
            &[Format::Bgra8Unorm, Format::Bgra8UnormSrgb],
            Format::Bgra8Unorm
        ),
        Format::Bgra8UnormSrgb
    );
    assert_eq!(
        select_surface_format(&[Format::Rgba8Unorm], Format::Bgra8Unorm),
        Format::Bgra8Unorm
    );
    assert!(is_srgb_format(Format::Rgba8UnormSrgb));
    assert!(!is_srgb_format(Format::Bgra8Unorm));
}
