//! Shared character- and line-oriented operations for block formatting

use super::Edit;

pub(super) fn collect(chars: &[char]) -> String {
    chars.iter().collect()
}

/// Shrink a selection so it excludes leading and trailing whitespace
pub(super) fn trim_selection(chars: &[char], mut start: usize, mut end: usize) -> (usize, usize) {
    while start < end && chars[start].is_whitespace() {
        start += 1;
    }
    while end > start && chars[end - 1].is_whitespace() {
        end -= 1;
    }
    (start, end)
}

/// Number of leading spaces and tabs
pub(super) fn indent_len(line: &[char]) -> usize {
    line.iter()
        .take_while(|c| **c == ' ' || **c == '\t')
        .count()
}

/// The contiguous lines touched by a block formatting command
pub(super) fn block(chars: &[char], start: usize, end: usize) -> (usize, usize, Vec<&[char]>) {
    let probe = if end > start && chars[end - 1] == '\n' {
        end - 1
    } else {
        end
    };
    let block_start = chars[..start]
        .iter()
        .rposition(|c| *c == '\n')
        .map_or(0, |i| i + 1);
    let block_end = chars[probe..]
        .iter()
        .position(|c| *c == '\n')
        .map_or(chars.len(), |i| probe + i);
    let lines = chars[block_start..block_end]
        .split(|c| *c == '\n')
        .collect();

    (block_start, block_end, lines)
}

/// Count the number of `>` markers at the start of a block quote line, including a following space
pub(super) fn content_indices(lines: &[&[char]]) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.iter().any(|c| !c.is_whitespace()))
        .map(|(i, _)| i)
        .collect()
}

/// Where a cursor ends up after a line's prefix changes length
pub(super) fn shift_cursor(col: usize, old_prefix: usize, new_prefix: usize) -> usize {
    if col >= old_prefix {
        col - old_prefix + new_prefix
    } else {
        new_prefix
    }
}

/// An edit that changes nothing, leaving the selection as it was
pub(super) fn no_op(start: usize, end: usize) -> Edit {
    Edit {
        start,
        end: start,
        replacement: String::new(),
        selection: (start, end),
    }
}
