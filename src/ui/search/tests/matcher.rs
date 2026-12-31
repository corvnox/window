// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::matcher::Matcher;
use super::super::query::SearchOptions;

#[test]
fn streaming_matcher_agrees_with_naive_ascii_word_search() {
    let alphabet = ['a', 'b', '_', ' '];
    let word = |character: char| character.is_alphanumeric() || character == '_';
    for length in 0..=6_usize {
        for mut encoded in 0..alphabet.len().pow(length as u32) {
            let text: Vec<char> = (0..length)
                .map(|_| {
                    let character = alphabet[encoded % alphabet.len()];
                    encoded /= alphabet.len();
                    character
                })
                .collect();
            for query in ["a", "aa", "ab", "a_", "a b", "_", " "] {
                let pattern: Vec<char> = query.chars().collect();
                let options = SearchOptions {
                    whole_word: true,
                    ..SearchOptions::default()
                };
                let mut matcher = Matcher::new(query, options);
                let mut actual: Vec<usize> = text
                    .iter()
                    .enumerate()
                    .filter_map(|(index, &character)| {
                        matcher
                            .push(character, (0, index), (0, index), word(character))
                            .map(|hit| hit.start.1)
                    })
                    .collect();
                actual.extend(matcher.finish_line().map(|hit| hit.start.1));
                let expected: Vec<usize> = text
                    .windows(pattern.len())
                    .enumerate()
                    .filter(|(index, window)| {
                        let end = *index + pattern.len();
                        *window == pattern.as_slice()
                            && (*index == 0 || !word(text[*index - 1]))
                            && (end == text.len() || !word(text[end]))
                    })
                    .map(|(index, _)| index)
                    .collect();
                assert_eq!(actual, expected, "text={text:?}, query={query:?}");
            }
        }
    }
}
