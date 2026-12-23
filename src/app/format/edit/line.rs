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

pub(super) fn rebuild_target_lines(
    lines: &[&[char]],
    targets: &[usize],
    mut transform: impl FnMut(usize, &[char]) -> String,
) -> String {
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            if targets.contains(&i) {
                transform(i, line)
            } else {
                collect(line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn block_selection(
    block_start: usize,
    replacement: &str,
    cursor: Option<usize>,
    cursor_col: usize,
) -> (usize, usize) {
    match cursor {
        Some(_) => {
            let pos = block_start + cursor_col;
            (pos, pos)
        }
        None => (block_start, block_start + replacement.chars().count()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_selection_removes_leading_and_trailing_whitespace() {
        let chars: Vec<char> = "  hello  ".chars().collect();
        assert_eq!(trim_selection(&chars, 0, chars.len()), (2, 7));
    }

    #[test]
    fn trim_selection_handles_whitespace_only_text() {
        let chars: Vec<char> = "   ".chars().collect();
        assert_eq!(trim_selection(&chars, 0, chars.len()), (3, 3));
    }

    #[test]
    fn indent_len_counts_spaces_and_tabs() {
        let spaces: Vec<char> = "  item".chars().collect();
        assert_eq!(indent_len(&spaces), 2);

        let tabs: Vec<char> = "\t  item".chars().collect();
        assert_eq!(indent_len(&tabs), 3);

        let none: Vec<char> = "item".chars().collect();
        assert_eq!(indent_len(&none), 0);
    }

    #[test]
    fn block_finds_the_contiguous_lines_for_a_selection() {
        let chars: Vec<char> = "one\ntwo\nthree".chars().collect();
        let (start, end, lines) = block(&chars, 4, 7);

        assert_eq!(start, 4);
        assert_eq!(end, 7);
        assert_eq!(
            lines.iter().map(|line| collect(line)).collect::<Vec<_>>(),
            vec!["two"]
        );
    }

    #[test]
    fn block_excludes_the_line_after_a_selection_ending_at_newline() {
        let chars: Vec<char> = "a\nb\nc".chars().collect();
        let (start, end, lines) = block(&chars, 0, 2);

        assert_eq!(start, 0);
        assert_eq!(end, 1);
        assert_eq!(
            lines.iter().map(|line| collect(line)).collect::<Vec<_>>(),
            vec!["a"]
        );
    }

    #[test]
    fn content_indices_skip_blank_lines() {
        let a: Vec<char> = "a".chars().collect();
        let blank: Vec<char> = "  ".chars().collect();
        let b: Vec<char> = "b".chars().collect();
        let lines = vec![a.as_slice(), blank.as_slice(), b.as_slice()];

        assert_eq!(content_indices(&lines), vec![0, 2]);
    }

    #[test]
    fn shift_cursor_moves_with_a_changed_line_prefix() {
        assert_eq!(shift_cursor(2, 2, 4), 4);
        assert_eq!(shift_cursor(5, 2, 4), 7);
        assert_eq!(shift_cursor(1, 2, 4), 4);
    }

    #[test]
    fn no_op_preserves_the_original_selection() {
        assert_eq!(
            no_op(3, 7),
            Edit {
                start: 3,
                end: 3,
                replacement: String::new(),
                selection: (3, 7),
            }
        );
    }

    #[test]
    fn rebuild_target_lines_preserves_untargeted_lines() {
        let a: Vec<char> = "a".chars().collect();
        let b: Vec<char> = "b".chars().collect();
        let c: Vec<char> = "c".chars().collect();
        let lines = vec![a.as_slice(), b.as_slice(), c.as_slice()];

        let rebuilt =
            rebuild_target_lines(&lines, &[0, 2], |_i, line| format!(">{}", collect(line)));

        assert_eq!(rebuilt, ">a\nb\n>c");
    }
}
