// SPDX-License-Identifier: GPL-3.0-or-later

//! KMP failure table construction.

pub(super) fn failure_table(pattern: &[char]) -> Vec<usize> {
    let mut failure = vec![0; pattern.len()];

    for i in 1..pattern.len() {
        let mut j = failure[i - 1];

        while j > 0 && pattern[i] != pattern[j] {
            j = failure[j - 1];
        }

        if pattern[i] == pattern[j] {
            j += 1;
        }

        failure[i] = j;
    }

    failure
}
