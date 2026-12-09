//! Enter-key continuation of list items and block quotes

use super::{
    Edit,
    line::collect,
    list::{self, Kind},
    quote,
};

/// What pressing Enter at `cursor` should do inside a list item or block quote: continue it on
/// the next line, or end it when the item is empty. `None` means Enter should behave normally
pub(super) fn continue_line(chars: &[char], cursor: usize) -> Option<Edit> {
    let line_start = chars[..cursor]
        .iter()
        .rposition(|c| *c == '\n')
        .map_or(0, |i| i + 1);
    let line_end = chars[cursor..]
        .iter()
        .position(|c| *c == '\n')
        .map_or(chars.len(), |i| cursor + i);
    let line = &chars[line_start..line_end];

    let quote_end = quote::prefix_len(line);
    let (indent, marker) = list::parse_prefix(&line[quote_end..]);
    if quote_end == 0 && marker.is_none() {
        return None;
    }

    let marker_start = quote_end + indent;
    let prefix_len = marker_start + marker.map_or(0, |(_, len)| len);
    if cursor - line_start < prefix_len {
        return None;
    }

    if line[prefix_len..].iter().all(|c| c.is_whitespace()) {
        return Some(end_item(
            line,
            line_start,
            line_end,
            quote_end,
            marker.is_some(),
        ));
    }

    // Start the next item, carrying along whatever follows the cursor
    let marker_text = marker.map_or_else(String::new, |(kind, len)| {
        next_marker(&line[marker_start..marker_start + len], kind)
    });
    let next = format!("{}{marker_text}", collect(&line[..marker_start]));
    let cursor_after = cursor + 1 + next.chars().count();

    Some(Edit {
        start: cursor,
        end: cursor,
        replacement: format!("\n{next}"),
        selection: (cursor_after, cursor_after),
    })
}

// An empty item ends the list (or the quote). A list item inside a quote only loses its list
// marker, so ending takes two steps and the quote isn't dropped by accident
fn end_item(
    line: &[char],
    line_start: usize,
    line_end: usize,
    quote_end: usize,
    has_list_marker: bool,
) -> Edit {
    let kept = if has_list_marker {
        collect(&line[..quote_end])
    } else {
        String::new()
    };
    let cursor = line_start + kept.chars().count();

    Edit {
        start: line_start,
        end: line_end,
        replacement: kept,
        selection: (cursor, cursor),
    }
}

// The marker for the item after one with `marker_text`: a number counts up, and a task starts
// unchecked
fn next_marker(marker_text: &[char], kind: Kind) -> String {
    match kind {
        Kind::Bullet => collect(marker_text),
        Kind::Task => format!("{} [ ] ", marker_text[0]),
        Kind::Numbered => {
            let digits = marker_text.len() - 2;
            let number: u64 = collect(&marker_text[..digits]).parse().unwrap_or(0);
            format!("{}{} ", number + 1, marker_text[digits])
        }
    }
}

#[cfg(test)]
mod tests;
