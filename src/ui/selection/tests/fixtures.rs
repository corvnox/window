// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_types::{CellPos, CellSize};

use super::super::SelectionSource;

pub(super) struct MockSource {
    pub(super) size: CellSize,
    pub(super) cells: Vec<Vec<Option<String>>>,
    pub(super) continuations: Vec<CellPos>,
}

impl MockSource {
    pub(super) fn rows(rows: &[&str]) -> Self {
        let cols = rows
            .iter()
            .map(|row| row.chars().count())
            .max()
            .unwrap_or(0);
        let cells = rows
            .iter()
            .map(|row| {
                let mut line: Vec<Option<String>> = row
                    .chars()
                    .map(|ch| (ch != ' ').then(|| ch.to_string()))
                    .collect();
                line.resize(cols, None);
                line
            })
            .collect();
        Self {
            size: CellSize::new(rows.len(), cols),
            cells,
            continuations: Vec::new(),
        }
    }
}

impl SelectionSource for MockSource {
    fn size(&self) -> CellSize {
        self.size
    }

    fn cell_text(&self, pos: CellPos) -> Option<&str> {
        self.cells.get(pos.row)?.get(pos.col)?.as_deref()
    }

    fn is_continuation(&self, pos: CellPos) -> bool {
        self.continuations.contains(&pos)
    }
}
