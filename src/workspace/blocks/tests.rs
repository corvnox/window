// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::ShellMarkKind;

use super::{BlockHistory, BlockSelection};

fn capture(start: usize, end: usize) -> String {
    format!("line-{start}..{end}")
}

fn run(history: &mut BlockHistory, kind: ShellMarkKind, line: usize, code: Option<i32>) -> bool {
    history.observe(kind, code, line, |start, end| match (start, end) {
        (1, 2) => "echo hi\u{1b}[31m".to_owned(),
        (2, 5) => "hi\u{200b}there".to_owned(),
        _ => capture(start, end),
    })
}

#[test]
fn records_command_output_and_exit_status_from_marks() {
    let mut history = BlockHistory::new(8);
    assert!(!run(&mut history, ShellMarkKind::PromptStart, 0, None));
    assert!(!run(&mut history, ShellMarkKind::PromptEnd, 1, None));
    assert!(!run(&mut history, ShellMarkKind::CommandStart, 2, None));
    assert!(run(&mut history, ShellMarkKind::CommandEnd, 5, Some(7)));
    assert_eq!(history.len(), 1);
    let block = history.selected().expect("block");
    assert_eq!(block.command, "echo hi[31m");
    assert_eq!(block.output, "hithere");
    assert_eq!(block.exit_code, Some(7));
    assert_eq!((block.start_line, block.end_line), (1, 5));
}

#[test]
fn bounds_history_and_navigation_wraps() {
    let mut history = BlockHistory::new(2);
    for index in 0..5 {
        history.observe(ShellMarkKind::PromptEnd, None, index * 3, |a, b| {
            format!("{a}-{b}")
        });
        history.observe(
            ShellMarkKind::CommandStart,
            None,
            index * 3 + 1,
            |_a, _b| String::new(),
        );
        history.observe(
            ShellMarkKind::CommandEnd,
            Some(index as i32),
            index * 3 + 2,
            |a, b| format!("{a}..{b}"),
        );
    }
    assert_eq!(history.len(), 2);
    assert_eq!(history.selected().map(|b| b.id), Some(4));
    assert_eq!(
        history.select(BlockSelection::Previous).map(|b| b.id),
        Some(3)
    );
    assert_eq!(
        history.select(BlockSelection::Previous).map(|b| b.id),
        Some(4)
    );
    assert_eq!(history.select(BlockSelection::Next).map(|b| b.id), Some(3));
    assert_eq!(
        history.select(BlockSelection::Newest).map(|b| b.id),
        Some(4)
    );
    history.clear();
    assert!(history.is_empty());
    assert_eq!(history.select(BlockSelection::Next), None);
}

#[test]
fn mark_without_prompt_end_is_ignored_and_text_is_bounded() {
    let mut history = BlockHistory::new(1);
    assert!(!history.observe(ShellMarkKind::CommandEnd, Some(1), 9, |_, _| "x".into()));
    history.observe(ShellMarkKind::PromptEnd, None, 0, |_, _| String::new());
    history.observe(ShellMarkKind::CommandStart, None, 1, |_, _| String::new());
    let huge = "a".repeat(20_000);
    assert!(history.observe(ShellMarkKind::CommandEnd, None, 2, |_, _| huge.clone()));
    assert_eq!(
        history.selected().map(|b| b.output.chars().count()),
        Some(16_384)
    );
}
