//! Markdown list transformations

use super::{
    Edit,
    line::{block, collect, content_indices, indent_len, no_op, shift_cursor},
};

const TASK_MARKER: &str = "- [ ] ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Bullet,
    Numbered,
    Task,
}

/// Add, convert or remove a list marker on every non-blank line touched by the selection
pub(super) fn toggle(chars: &[char], start: usize, end: usize, kind: Kind) -> Edit {
    let (block_start, block_end, lines) = block(chars, start, end);
    let mut targets = content_indices(&lines);

    if targets.is_empty() {
        if lines.len() > 1 {
            return no_op(start, end);
        }
        targets.push(0);
    }

    let remove = targets
        .iter()
        .all(|&i| matches!(parse_prefix(lines[i]), (_, Some((current, _))) if current == kind));
    let cursor = (start == end).then(|| start - block_start);
    let (replacement, cursor_col) = rebuild_lines(&lines, &targets, kind, remove, cursor);
    let selection = cursor.map_or(
        (block_start, block_start + replacement.chars().count()),
        |_| (block_start + cursor_col, block_start + cursor_col),
    );

    Edit {
        start: block_start,
        end: block_end,
        replacement,
        selection,
    }
}

/// Split a line into its indent length and any list marker (kind, marker length in characters)
pub(super) fn parse_prefix(line: &[char]) -> (usize, Option<(Kind, usize)>) {
    let indent = indent_len(line);
    let rest = &line[indent..];

    if rest.len() >= 2 && matches!(rest[0], '-' | '*' | '+') && rest[1] == ' ' {
        if starts_with_checkbox(&rest[2..]) {
            return (indent, Some((Kind::Task, TASK_MARKER.len())));
        }
        return (indent, Some((Kind::Bullet, 2)));
    }

    let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    if (1..=9).contains(&digits)
        && rest.len() > digits + 1
        && matches!(rest[digits], '.' | ')')
        && rest[digits + 1] == ' '
    {
        return (indent, Some((Kind::Numbered, digits + 2)));
    }

    (indent, None)
}

// Does this text start with a task checkbox (`[ ] `, `[x] ` or `[X] `)?
fn starts_with_checkbox(text: &[char]) -> bool {
    text.len() >= 4
        && text[0] == '['
        && matches!(text[1], ' ' | 'x' | 'X')
        && text[2] == ']'
        && text[3] == ' '
}

// A list marker for a given kind, incrementing the number for numbered lists
fn marker(kind: Kind, number: &mut usize) -> String {
    match kind {
        Kind::Bullet => "- ".to_owned(),
        Kind::Task => TASK_MARKER.to_owned(),
        Kind::Numbered => {
            let marker = format!("{number}. ");
            *number += 1;
            marker
        }
    }
}

// Rebuild the touched lines and calculate the cursor position in the rebuilt block
fn rebuild_lines(
    lines: &[&[char]],
    targets: &[usize],
    kind: Kind,
    remove: bool,
    cursor: Option<usize>,
) -> (String, usize) {
    let mut cursor_col = 0;
    let mut number = 1;
    let mut rebuilt = Vec::with_capacity(lines.len());

    for (i, line) in lines.iter().enumerate() {
        if !targets.contains(&i) {
            rebuilt.push(collect(line));
            continue;
        }

        let (indent, old_marker) = parse_prefix(line);
        let old_prefix = indent + old_marker.map_or(0, |(_, len)| len);
        let keep_task =
            !remove && kind == Kind::Task && matches!(old_marker, Some((Kind::Task, _)));
        let new_marker = if remove {
            String::new()
        } else if keep_task {
            collect(&line[indent..old_prefix])
        } else {
            marker(kind, &mut number)
        };
        let new_prefix = indent + new_marker.chars().count();

        if let Some(col) = cursor {
            cursor_col = shift_cursor(col, old_prefix, new_prefix);
        }

        rebuilt.push(format!(
            "{}{}{}",
            collect(&line[..indent]),
            new_marker,
            collect(&line[old_prefix..])
        ));
    }

    (rebuilt.join("\n"), cursor_col)
}
