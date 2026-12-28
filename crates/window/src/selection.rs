// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only selection of the visible terminal grid.

use corvnox_kernel::{CellWidth, Screen};
use corvnox_render::CellMetrics;
use corvnox_types::CellPos;
use winit::dpi::PhysicalPosition;

type Point = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Selection {
    start: Point,
    end: Point,
    offset: usize,
}

impl Selection {
    fn new(a: Point, b: Point, screen: &Screen, offset: usize) -> Self {
        let offset = screen.clamp_viewport_offset(offset);
        let (mut start, mut end) = (a.min(b), a.max(b));

        if screen
            .viewport_cell(offset, CellPos::new(start.0, start.1))
            .is_some_and(|cell| cell.width() == CellWidth::Continuation)
        {
            start.1 = start.1.saturating_sub(1);
        }

        if screen
            .viewport_cell(offset, CellPos::new(end.0, end.1))
            .is_some_and(|cell| cell.width() == CellWidth::Wide)
        {
            end.1 = (end.1 + 1).min(screen.size().cols.saturating_sub(1));
        }

        Self { start, end, offset }
    }

    fn span(&self, row: usize, cols: usize) -> Option<(usize, usize)> {
        if row < self.start.0 || row > self.end.0 {
            return None;
        }

        let left = if row == self.start.0 { self.start.1 } else { 0 };
        let right = if row == self.end.0 {
            self.end.1 + 1
        } else {
            cols
        };

        Some((left.min(cols), right.min(cols)))
    }

    pub(crate) fn text(&self, screen: &Screen) -> String {
        let mut output = String::new();
        let size = screen.size();

        for row in self.start.0..=self.end.0 {
            let Some((left, mut right)) = self.span(row, size.cols) else {
                continue;
            };

            if right == size.cols {
                while right > left
                    && screen
                        .viewport_cell(self.offset, CellPos::new(row, right - 1))
                        .is_some_and(|cell| cell.is_blank())
                {
                    right -= 1;
                }
            }

            for col in left..right {
                let pos = CellPos::new(row, col);

                if screen
                    .viewport_cell(self.offset, pos)
                    .is_some_and(|cell| cell.width() == CellWidth::Continuation)
                {
                    continue;
                }

                output.push_str(screen.viewport_text_at(self.offset, pos).unwrap_or(" "));
            }

            if row < self.end.0 && !screen.viewport_row_wrapped(self.offset, row) {
                output.push('\n');
            }
        }

        output
    }

    pub(crate) fn paint(
        &self,
        buffer: &mut [u32],
        stride: usize,
        frame_size: (u32, u32),
        metrics: CellMetrics,
        cols: usize,
    ) {
        if stride == 0 {
            return;
        }

        let padding = metrics.padding() as usize;
        let cw = metrics.cell_width() as usize;
        let ch = metrics.cell_height() as usize;
        let width = stride.min(frame_size.0 as usize);
        let height = frame_size.1 as usize;

        for row in self.start.0..=self.end.0 {
            let Some((left, right)) = self.span(row, cols) else {
                continue;
            };

            let x0 = (padding + left * cw).min(width);
            let x1 = (padding + right * cw).min(width);
            let y0 = (padding + row * ch).min(height);
            let y1 = (y0 + ch).min(height);

            for line in buffer.chunks_mut(stride).take(y1).skip(y0) {
                let start = x0.min(line.len());
                let end = x1.min(line.len());

                for pixel in &mut line[start..end] {
                    *pixel ^= 0x00ff_ffff;
                }
            }
        }
    }
}

fn hit_cell(
    position: PhysicalPosition<f64>,
    metrics: CellMetrics,
    cols: usize,
    rows: usize,
    clamp: bool,
) -> Option<Point> {
    if rows == 0 || cols == 0 || !position.x.is_finite() || !position.y.is_finite() {
        return None;
    }

    let padding = f64::from(metrics.padding());
    let col = ((position.x - padding) / f64::from(metrics.cell_width())).floor();
    let row = ((position.y - padding) / f64::from(metrics.cell_height())).floor();

    if !clamp && (col < 0.0 || row < 0.0 || col >= cols as f64 || row >= rows as f64) {
        return None;
    }

    Some((
        row.clamp(0.0, (rows - 1) as f64) as usize,
        col.clamp(0.0, (cols - 1) as f64) as usize,
    ))
}

#[derive(Default)]
pub(crate) struct SelectionState {
    pointer: Option<PhysicalPosition<f64>>,
    anchor: Option<Point>,
    range: Option<Selection>,
}

impl SelectionState {
    pub(crate) fn select_range(
        &mut self,
        screen: &Screen,
        start: (usize, usize),
        end: (usize, usize),
        offset: usize,
    ) {
        self.anchor = None;
        let size = screen.size();

        self.range =
            if start.0 < size.rows && end.0 < size.rows && start.1 < size.cols && end.1 < size.cols
            {
                Some(Selection::new(start, end, screen, offset))
            } else {
                None
            };
    }

    pub(crate) fn select_screen(&mut self, screen: &Screen, offset: usize) {
        self.anchor = None;
        let size = screen.size();

        self.range = if size.rows == 0 || size.cols == 0 {
            None
        } else {
            Some(Selection::new(
                (0, 0),
                (size.rows - 1, size.cols - 1),
                screen,
                offset,
            ))
        };
    }

    pub(crate) fn range(&self) -> Option<Selection> {
        self.range
    }

    pub(crate) fn clear(&mut self) -> bool {
        self.anchor = None;
        self.range.take().is_some()
    }

    pub(crate) fn stop_drag(&mut self) {
        self.anchor = None;
        self.pointer = None;
    }

    pub(crate) fn press(&mut self, metrics: CellMetrics, screen: &Screen) -> bool {
        let size = screen.size();
        self.anchor = self
            .pointer
            .and_then(|position| hit_cell(position, metrics, size.cols, size.rows, false));
        self.range.take().is_some()
    }

    pub(crate) fn release(&mut self) -> bool {
        self.anchor.take().is_some() && self.range.is_some()
    }

    pub(crate) fn moved(
        &mut self,
        position: PhysicalPosition<f64>,
        metrics: CellMetrics,
        screen: &Screen,
        offset: usize,
    ) -> bool {
        self.pointer = Some(position);

        let Some(anchor) = self.anchor else {
            return false;
        };

        let size = screen.size();

        let Some(end) = hit_cell(position, metrics, size.cols, size.rows, true) else {
            return false;
        };

        let range = (anchor != end).then(|| Selection::new(anchor, end, screen, offset));

        if self.range == range {
            return false;
        }

        self.range = range;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_screen_copies_visible_grid() {
        use corvnox_kernel::{Terminal, TerminalConfig};

        let mut terminal = Terminal::new(TerminalConfig::new(4, 2));
        terminal.feed_str("ab\r\ncd");

        let mut selection = SelectionState::default();
        selection.select_screen(terminal.screen(), 0);

        assert_eq!(selection.range().unwrap().text(terminal.screen()), "ab\ncd",);
        assert!(!selection.release());
    }

    #[test]
    fn hit_testing_respects_padding() {
        let metrics = CellMetrics::new(10, 20, 12).unwrap();

        assert_eq!(
            hit_cell(PhysicalPosition::new(12.0, 12.0), metrics, 4, 3, false),
            Some((0, 0))
        );

        assert_eq!(
            hit_cell(PhysicalPosition::new(5.0, 5.0), metrics, 4, 3, false),
            None
        );

        assert_eq!(
            hit_cell(PhysicalPosition::new(500.0, 500.0), metrics, 4, 3, true),
            Some((2, 3))
        );
    }

    #[test]
    fn multiline_selection_spans() {
        let selection = Selection {
            start: (0, 2),
            end: (2, 1),
            offset: 0,
        };

        assert_eq!(selection.span(0, 8), Some((2, 8)));
        assert_eq!(selection.span(1, 8), Some((0, 8)));
        assert_eq!(selection.span(2, 8), Some((0, 2)));
        assert_eq!(selection.span(3, 8), None);
    }

    #[test]
    fn overlay_preserves_unselected_pixels() {
        let metrics = CellMetrics::new(10, 20, 12).unwrap();
        let selection = Selection {
            start: (0, 0),
            end: (0, 0),
            offset: 0,
        };
        let mut buffer = vec![0x00112233; 60 * 60];

        selection.paint(&mut buffer, 60, (60, 60), metrics, 2);

        assert_eq!(buffer[12 * 60 + 12], 0x00eeddcc);
        assert_eq!(buffer[12 * 60 + 11], 0x00112233);
        assert_eq!(buffer[12 * 60 + 22], 0x00112233);
    }
}

#[cfg(test)]
mod text_tests {
    use super::*;
    use crate::session_bridge::SessionBridge;
    use corvnox_platform::{PtySize, SpawnSpec};
    use std::time::{Duration, Instant};

    fn terminal_with(text: &str, cols: u16) -> Result<SessionBridge, Box<dyn std::error::Error>> {
        let spec = SpawnSpec::new("/bin/sh")
            .arg("-c")
            .arg("printf '%s' \"$1\"")
            .arg("corvnox-selection")
            .arg(text)
            .size(PtySize::new(4, cols));

        let mut session = SessionBridge::spawn(spec)?;
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut eof = false;
        let mut exited = false;

        loop {
            let report = session.pump()?;
            eof |= report.eof;

            if let Some(exit) = report.exit {
                assert!(exit.success());
                exited = true;
            }

            if eof && exited {
                return Ok(session);
            }

            if Instant::now() >= deadline {
                return Err(std::io::Error::other("Selection test timed out").into());
            }

            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn copies_complete_wide_characters() -> Result<(), Box<dyn std::error::Error>> {
        let session = terminal_with("A中B\r\nnext", 8)?;
        let screen = session.pane().terminal().screen();
        let selection = Selection::new((1, 1), (0, 2), screen, 0);

        assert_eq!(selection.start, (0, 1));
        assert_eq!(selection.text(screen), "中B\nne");

        let wide = Selection::new((0, 1), (0, 1), screen, 0);
        assert_eq!(wide.text(screen), "中");

        Ok(())
    }

    #[test]
    fn historical_selection_copies_stored_cells() -> Result<(), Box<dyn std::error::Error>> {
        let session = terminal_with("A中B\r\nfour\r\nfive\r\nsix\r\nseven", 8)?;
        let screen = session.pane().terminal().screen();
        let selection = Selection::new((0, 2), (0, 3), screen, 1);

        assert_eq!(selection.text(screen), "中B");
        Ok(())
    }

    #[test]
    fn soft_wrapped_rows_copy_without_newline() -> Result<(), Box<dyn std::error::Error>> {
        let session = terminal_with("abcde", 4)?;
        let screen = session.pane().terminal().screen();
        let selection = Selection::new((0, 0), (1, 0), screen, 0);

        assert_eq!(selection.text(screen), "abcde");
        Ok(())
    }
}
