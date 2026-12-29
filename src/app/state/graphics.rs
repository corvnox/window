// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-pane graphics pipeline helpers: kernel events to image store and render
//! image layers.

use corvnox_graphics::{GraphicsOutcome, GraphicsPayload, GraphicsStore, Limits};
use corvnox_kernel::GraphicsEvent;
use corvnox_render::{CellMetrics, ImageLayer};

/// Creates a bounded graphics store with default quotas.
pub(crate) fn new_store() -> GraphicsStore {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(8, 16);
    store
}

/// Routes a kernel graphics event into the pane's bounded store.
pub(crate) fn handle_kernel_event(
    store: &mut GraphicsStore,
    event: GraphicsEvent,
    cell_width: u32,
    cell_height: u32,
) -> GraphicsOutcome {
    store.set_cell_size(cell_width.max(1), cell_height.max(1));
    let row =
        |cursor: corvnox_types::CellPos| -> u32 { u32::try_from(cursor.row).unwrap_or(u32::MAX) };
    let col =
        |cursor: corvnox_types::CellPos| -> u32 { u32::try_from(cursor.col).unwrap_or(u32::MAX) };
    match event {
        GraphicsEvent::Iterm2 { payload, cursor } => store.handle(GraphicsPayload::Iterm2 {
            payload: &payload,
            row: row(cursor),
            col: col(cursor),
        }),
        GraphicsEvent::Sixel {
            params,
            payload,
            cursor,
        } => store.handle(GraphicsPayload::Sixel {
            params,
            payload: &payload,
            row: row(cursor),
            col: col(cursor),
        }),
        GraphicsEvent::Kitty { payload, cursor } => store.handle(GraphicsPayload::Kitty {
            payload: &payload,
            row: row(cursor),
            col: col(cursor),
        }),
        GraphicsEvent::Clear => {
            store.clear();
            GraphicsOutcome {
                changed: true,
                replies: Vec::new(),
            }
        }
    }
}

/// Builds renderer image layers for all active placements, ordered by `z`
/// (stable for equal `z`).
pub(crate) fn image_layers<'a>(
    store: &'a GraphicsStore,
    metrics: CellMetrics,
    scroll_offset: usize,
) -> Vec<ImageLayer<'a>> {
    let mut placements: Vec<&corvnox_graphics::Placement> = store.placements().iter().collect();
    placements.sort_by_key(|placement| placement.z);
    let cell_w = i64::from(metrics.cell_width());
    let cell_h = i64::from(metrics.cell_height());
    let padding = i64::from(metrics.padding());
    let viewport_shift = i64::try_from(scroll_offset)
        .unwrap_or(i64::MAX)
        .saturating_mul(cell_h);
    let mut layers = Vec::with_capacity(placements.len());
    for placement in placements {
        if placement.cols == 0 || placement.rows == 0 {
            continue;
        }
        let Some(image) = store.image(placement.image_id) else {
            continue;
        };
        if image.width == 0 || image.height == 0 {
            continue;
        }
        let dest_x = padding
            .saturating_add(i64::from(placement.col).saturating_mul(cell_w))
            .saturating_add(i64::from(placement.x_offset));
        let dest_y = padding
            .saturating_add(i64::from(placement.row).saturating_mul(cell_h))
            .saturating_add(viewport_shift)
            .saturating_add(i64::from(placement.y_offset));
        let dest_w = i64::from(placement.cols).saturating_mul(cell_w);
        let dest_h = i64::from(placement.rows).saturating_mul(cell_h);
        if dest_w <= 0 || dest_h <= 0 {
            continue;
        }
        let clamp_i32 =
            |value: i64| -> i32 { value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32 };
        let clamp_u32 = |value: i64| -> u32 { value.min(i64::from(u32::MAX)) as u32 };
        layers.push(ImageLayer::new(
            &image.pixels,
            image.width,
            image.height,
            clamp_i32(dest_x),
            clamp_i32(dest_y),
            clamp_u32(dest_w),
            clamp_u32(dest_h),
        ));
    }
    layers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_bytes() -> Vec<u8> {
        // 1x1 RGBA PNG built with stored deflate + CRC32.
        fn crc32(bytes: &[u8]) -> u32 {
            let mut crc = 0xffff_ffff_u32;
            for &byte in bytes {
                crc ^= u32::from(byte);
                for _ in 0..8 {
                    let mask = 0u32.wrapping_sub(crc & 1);
                    crc = (crc >> 1) ^ (0xedb8_8320 & mask);
                }
            }
            !crc
        }
        fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
            let mut out = Vec::new();
            out.extend_from_slice(&(data.len() as u32).to_be_bytes());
            out.extend_from_slice(kind);
            out.extend_from_slice(data);
            let mut crc_input = Vec::from(*kind);
            crc_input.extend_from_slice(data);
            out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
            out
        }
        let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&1u32.to_be_bytes());
        ihdr.extend_from_slice(&1u32.to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        png.extend_from_slice(&chunk(b"IHDR", &ihdr));
        let raw = [0u8, 255, 0, 0, 255];
        let mut zlib = vec![0x78, 0x01, 0x01];
        zlib.extend_from_slice(&(raw.len() as u16).to_le_bytes());
        zlib.extend_from_slice(&(!(raw.len() as u16)).to_le_bytes());
        zlib.extend_from_slice(&raw);
        let mut a = 1u32;
        let mut b = 0u32;
        for &byte in &raw {
            a = (a + u32::from(byte)) % 65521;
            b = (b + a) % 65521;
        }
        zlib.extend_from_slice(&((b << 16) | a).to_be_bytes());
        png.extend_from_slice(&chunk(b"IDAT", &zlib));
        png.extend_from_slice(&chunk(b"IEND", &[]));
        png
    }

    #[test]
    fn builds_layers_in_z_order_and_clamps_geometry() {
        let mut store = new_store();
        let png = png_bytes();
        let payload = format!("File=inline=1:{}", base64(&png));
        let outcome = store.handle(GraphicsPayload::Iterm2 {
            payload: payload.as_bytes(),
            row: 2,
            col: 3,
        });
        assert!(outcome.changed);
        store.set_cell_size(10, 20);
        let metrics = CellMetrics::new(10, 20, 4).expect("metrics");
        let layers = image_layers(&store, metrics, 0);
        assert_eq!(layers.len(), 1);
        assert_eq!((layers[0].dest_x, layers[0].dest_y), (34, 44));
        assert_eq!((layers[0].width, layers[0].height), (1, 1));
        assert_eq!(&layers[0].pixels[..4], &[255, 0, 0, 255]);
    }

    #[test]
    fn scroll_offset_shifts_image_layers_with_viewport() {
        let mut store = new_store();
        let png = png_bytes();
        let payload = format!("File=inline=1:{}", base64(&png));
        assert!(
            store
                .handle(GraphicsPayload::Iterm2 {
                    payload: payload.as_bytes(),
                    row: 2,
                    col: 3,
                })
                .changed
        );
        store.set_cell_size(10, 20);
        let metrics = CellMetrics::new(10, 20, 4).expect("metrics");
        let base = image_layers(&store, metrics, 0);
        let scrolled = image_layers(&store, metrics, 2);
        assert_eq!((base[0].dest_x, base[0].dest_y), (34, 44));
        assert_eq!(scrolled[0].dest_y, 84);
        assert_eq!(scrolled[0].dest_x, 34);
    }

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

    #[test]
    fn clear_event_drops_all_placements_without_replies() {
        let mut store = new_store();
        let rgb = base64(&[255, 0, 0]);
        let kitty = format!("Ga=T,f=24,s=1,v=1,i=9;{rgb}");
        let outcome = handle_kernel_event(
            &mut store,
            GraphicsEvent::Kitty {
                payload: kitty.as_bytes().to_vec(),
                cursor: corvnox_types::CellPos::new(0, 0),
            },
            10,
            20,
        );
        assert!(outcome.changed);
        assert_eq!(store.placement_count(), 1);
        let cleared = handle_kernel_event(&mut store, GraphicsEvent::Clear, 10, 20);
        assert!(cleared.changed);
        assert!(cleared.replies.is_empty());
        assert_eq!(store.placement_count(), 0);
        assert_eq!(store.image_count(), 0);
    }

    fn base64(bytes: &[u8]) -> String {
        const TABLE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let b0 = u32::from(chunk[0]);
            let b1 = u32::from(*chunk.get(1).unwrap_or(&0));
            let b2 = u32::from(*chunk.get(2).unwrap_or(&0));
            let triple = (b0 << 16) | (b1 << 8) | b2;
            out.push(TABLE[((triple >> 18) & 63) as usize] as char);
            out.push(TABLE[((triple >> 12) & 63) as usize] as char);
            if chunk.len() > 1 {
                out.push(TABLE[((triple >> 6) & 63) as usize] as char);
            } else {
                out.push('=');
            }
            if chunk.len() > 2 {
                out.push(TABLE[(triple & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
        out
    }
}
