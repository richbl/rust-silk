//! Indent and unindent transformations

use super::{
    Edit, IndentStyle,
    line::{block, collect, content_indices, no_op, shift_cursor},
    list,
};

/// Indent (or unindent) the lines touched by the selection by one level. A list item brings its
/// nested items (the more-indented lines right below it) along
pub(super) fn shift(
    chars: &[char],
    start: usize,
    end: usize,
    style: IndentStyle,
    outdent: bool,
) -> Edit {
    let (block_start, block_end, lines) = block_with_children(chars, start, end, style);
    let mut targets = content_indices(&lines);

    if targets.is_empty() {
        if lines.len() > 1 {
            return no_op(start, end);
        }
        targets.push(0); // A cursor on a blank line
    }

    let unit: Vec<char> = style.unit().chars().collect();
    let cursor = (start == end).then(|| start - block_start);
    let mut cursor_col = 0;
    let mut changed = false;
    let mut rebuilt = Vec::with_capacity(lines.len());

    for (i, line) in lines.iter().enumerate() {
        if !targets.contains(&i) {
            rebuilt.push(collect(line));
            continue;
        }

        let (prefix_removed, prefix_added) = if outdent {
            (removable_indent(line, style), 0)
        } else {
            (0, unit.len())
        };

        if let (0, Some(col)) = (i, cursor) {
            cursor_col = shift_cursor(col, prefix_removed, prefix_added);
        }

        changed |= prefix_removed > 0 || prefix_added > 0;
        rebuilt.push(format!("{}{}", collect(&unit[..prefix_added]), collect(&line[prefix_removed..])));
    }

    if !changed {
        return no_op(start, end);
    }

    let replacement = rebuilt.join("\n");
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

// Width of a line's leading whitespace in columns (a tab counts as one indent width)
fn columns(line: &[char], style: IndentStyle) -> usize {
    line.iter()
        .map_while(|c| match c {
            ' ' => Some(1),
            '\t' => Some(style.width.max(1)),
            _ => None,
        })
        .sum()
}

// How many leading characters make up one level of indentation to remove: a tab, or up to one
// indent width of spaces
fn removable_indent(line: &[char], style: IndentStyle) -> usize {
    if line.first() == Some(&'\t') {
        return 1;
    }

    line.iter()
        .take(style.width.max(1))
        .take_while(|c| **c == ' ')
        .count()
}

// The lines touched by the selection, extended to include the nested lines below a list item
fn block_with_children(
    chars: &[char],
    start: usize,
    end: usize,
    style: IndentStyle,
) -> (usize, usize, Vec<&[char]>) {
    let (block_start, mut block_end, lines) = block(chars, start, end);

    let Some(last) = lines.last() else {
        return (block_start, block_end, lines);
    };
    if list::parse_prefix(last).1.is_none() {
        return (block_start, block_end, lines);
    }

    let parent = columns(last, style);

    // `block_end` sits on the newline that ends the block (or at the end of the text)
    while block_end < chars.len() {
        let next_start = block_end + 1;
        let next_end = chars[next_start..]
            .iter()
            .position(|c| *c == '\n')
            .map_or(chars.len(), |i| next_start + i);
        let next = &chars[next_start..next_end];

        if next.iter().all(|c| c.is_whitespace()) || columns(next, style) <= parent {
            break;
        }
        block_end = next_end;
    }

    let lines = chars[block_start..block_end]
        .split(|c| *c == '\n')
        .collect();

    (block_start, block_end, lines)
}
