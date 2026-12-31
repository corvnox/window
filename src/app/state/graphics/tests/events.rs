// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel event flow tests through the graphics store into rendered pixels.

use corvnox_kernel::GraphicsEvent;
use corvnox_render::CellMetrics;

use super::super::{handle_kernel_event, image_layers, new_store};
use super::support::{base64, png_bytes};

#[test]
fn kernel_events_flow_through_store_into_rendered_pixels() {
    use corvnox_kernel::{Terminal, TerminalConfig};
    use corvnox_render::{Rgb8, SoftwareRenderer, Theme};

    let mut terminal = Terminal::new(TerminalConfig::new(10, 5));
    let png = png_bytes();
    let iterm = format!(
        "\x1b[?25l\x1b[3;4H\x1b]1337;File=inline=1:{}\x07",
        base64(&png)
    );
    terminal.feed_str(&iterm);
    let events: Vec<_> = terminal
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            corvnox_kernel::CoreEvent::Graphics(event) => Some(event),
            _ => None,
        })
        .collect();
    assert_eq!(events.len(), 1);
    let mut store = new_store();
    for event in events {
        let outcome = handle_kernel_event(&mut store, event, 10, 20);
        assert!(outcome.changed);
    }
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 1);

    // Kitty RGB image at cursor 0,0.
    let rgb = base64(&[255, 0, 0]);
    let kitty = format!("\x1b[1;1H\x1b_Ga=T,f=24,s=1,v=1,i=9;{rgb}\x1b\\");
    terminal.feed_str(&kitty);
    let kitty_events: Vec<_> = terminal
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            corvnox_kernel::CoreEvent::Graphics(event) => Some(event),
            _ => None,
        })
        .collect();
    assert_eq!(kitty_events.len(), 1);
    for event in kitty_events {
        assert!(handle_kernel_event(&mut store, event, 10, 20).changed);
    }
    // Kitty query produces a protocol reply.
    let query = handle_kernel_event(
        &mut store,
        GraphicsEvent::Kitty {
            payload: b"Ga=q,i=9".to_vec(),
            cursor: corvnox_types::CellPos::new(0, 0),
        },
        10,
        20,
    );
    assert!(
        query
            .replies
            .iter()
            .any(|reply| String::from_utf8_lossy(reply).contains("OK"))
    );
    // Sixel simple red sixel column.
    let sixel_event = GraphicsEvent::Sixel {
        params: [0, 1, 0],
        payload: b"#0;2;100;0;0~".to_vec(),
        cursor: corvnox_types::CellPos::new(3, 2),
    };
    assert!(handle_kernel_event(&mut store, sixel_event, 10, 20).changed);

    let metrics = CellMetrics::new(10, 20, 4).expect("metrics");
    let layers = image_layers(&store, metrics, 0);
    assert_eq!(layers.len(), 3);
    // Stable z order keeps insertion order for equal z.
    let renderer = SoftwareRenderer::new(metrics);
    let surface = renderer
        .render_themed_with_images(&terminal, Theme::default(), &layers)
        .expect("render");
    // iTerm2 1x1 red image at row 2 col 3 -> pixel (4+30, 4+40).
    assert_eq!(surface.pixel(34, 44), Some(Rgb8::new(255, 0, 0)));
    // Kitty 1x1 red at 0,0.
    assert_eq!(surface.pixel(4, 4), Some(Rgb8::new(255, 0, 0)));
    // Sixel red column at row 3 col 2.
    assert_eq!(surface.pixel(24, 64), Some(Rgb8::new(255, 0, 0)));
}
