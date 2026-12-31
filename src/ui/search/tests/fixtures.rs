// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::Screen;

use super::super::find::find;
use super::super::query::SearchOptions;
use super::super::result::SearchResults;

pub(super) fn find_default(screen: &Screen, query: &str) -> SearchResults {
    find(screen, query, SearchOptions::default())
}
