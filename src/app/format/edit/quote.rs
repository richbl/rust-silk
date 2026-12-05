//! Block quote transformations

use super::{
    Edit,
    line::{block, collect, content_indices, indent_len, no_op, shift_cursor},
};

/// Add or remove a block quote marker on the lines touched by the selection. Blank lines between
/// quoted lines are quoted too, so a multi-paragraph selection stays a single quote
pub(super) fn toggle(chars: &[char], start: usize, end: usize) -> Edit {
    let (block_start, block_end, lines) = block(chars, start, end);
    let content = content_indices(&lines);

    let (Some(&first), Some(&last)) = (content.first(), content.last()) else {
        if lines.len() > 1 {
            return no_op(start, end);
        }
        return Edit {
            start: block_start,
            end: block_end,
            replacement: "> ".to_owned(),
            selection: (block_start + 2, block_start + 2),
        };
    };

    let remove = content
        .iter()
        .all(|&i| marker_len(lines[i], indent_len(lines[i])).is_some());
    let cursor = (start == end).then(|| start - block_start);
    let (replacement, cursor_col) = rebuild_lines(&lines, &content, first, last, remove, cursor);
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

// Length of a block quote marker (`>` plus one optional space) after the indent, if present
fn marker_len(line: &[char], indent: usize) -> Option<usize> {
    let rest = &line[indent..];
    (rest.first() == Some(&'>')).then(|| 1 + usize::from(rest.get(1) == Some(&' ')))
}

/// Length of all block quote markers at the start of a line (including indent), or 0 if none
pub(super) fn prefix_len(line: &[char]) -> usize {
    let indent = indent_len(line);
    let mut pos = indent;

    while let Some(len) = marker_len(line, pos) {
        pos += len;
    }

    if pos > indent { pos } else { 0 }
}

// Rebuild the touched lines of a block quote, adding or removing the `>` marker as needed
fn rebuild_lines(
    lines: &[&[char]],
    content: &[usize],
    first: usize,
    last: usize,
    remove: bool,
    cursor: Option<usize>,
) -> (String, usize) {
    let mut cursor_col = 0;
    let mut rebuilt = Vec::with_capacity(lines.len());

    for (i, line) in lines.iter().enumerate() {
        let (rebuilt_line, line_cursor) =
            rebuild_line(line, i, content, first, last, remove, cursor);
        rebuilt.push(rebuilt_line);
        if let Some(col) = line_cursor {
            cursor_col = col;
        }
    }

    (rebuilt.join("\n"), cursor_col)
}

// Rebuild a single line of a block quote, adding or removing the `>` marker as needed
fn rebuild_line(
    line: &[char],
    i: usize,
    content: &[usize],
    first: usize,
    last: usize,
    remove: bool,
    cursor: Option<usize>,
) -> (String, Option<usize>) {
    if i < first || i > last {
        return (collect(line), None);
    }

    if !content.contains(&i) {
        return (
            if remove {
                collect(line)
            } else {
                ">".to_owned()
            },
            None,
        );
    }

    let indent = indent_len(line);
    let old_marker = marker_len(line, indent);
    let old_prefix = indent + old_marker.unwrap_or(0);
    let new_marker_len = match (remove, old_marker) {
        (true, _) => 0,
        (false, Some(len)) => len,
        (false, None) => 2,
    };
    let cursor_col = cursor.map(|col| shift_cursor(col, old_prefix, indent + new_marker_len));

    let rebuilt = if remove || old_marker.is_none() {
        let new_marker = if remove { "" } else { "> " };
        format!(
            "{}{}{}",
            collect(&line[..indent]),
            new_marker,
            collect(&line[old_prefix..])
        )
    } else {
        collect(line)
    };

    (rebuilt, cursor_col)
}

#[cfg(test)]
mod tests {

    use crate::app::FormatKind;
    use crate::app::format::edit::tests::run;

    #[test]
    fn quote_prefixes_the_cursor_line_and_keeps_the_cursor_in_place() {
        let (out, s) = run(FormatKind::Quote, "one\ntwo", (6, 6));
        assert_eq!(out, "one\n> two");
        assert_eq!(s, (8, 8));
    }

    #[test]
    fn quote_toggles_off() {
        let (out, _) = run(FormatKind::Quote, "> a\n> b", (0, 7));
        assert_eq!(out, "a\nb");
    }

    #[test]
    fn quote_keeps_a_multi_paragraph_selection_as_one_quote() {
        let text = "a\n\nb";
        let (out, _) = run(FormatKind::Quote, text, (0, text.chars().count()));
        assert_eq!(out, "> a\n>\n> b");

        let (back, _) = run(FormatKind::Quote, &out, (0, out.chars().count()));
        assert_eq!(back, text);
    }

    #[test]
    fn quote_only_quotes_lines_that_are_not_already_quoted() {
        let (out, _) = run(FormatKind::Quote, "> a\nb", (0, 5));
        assert_eq!(out, "> a\n> b");
    }

    #[test]
    fn quote_wraps_list_items_and_preserves_indentation() {
        let (out, _) = run(FormatKind::Quote, "  - item", (4, 4));
        assert_eq!(out, "  > - item");
    }

    #[test]
    fn quote_on_a_blank_line_starts_a_quote() {
        let (out, s) = run(FormatKind::Quote, "", (0, 0));
        assert_eq!(out, "> ");
        assert_eq!(s, (2, 2));
    }

    #[test]
    fn quote_handles_markers_without_a_trailing_space() {
        let (out, _) = run(FormatKind::Quote, ">tight", (0, 0));
        assert_eq!(out, "tight");
    }
}
