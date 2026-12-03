//! Heading transformations

use super::{
    Edit,
    line::{block, collect, indent_len, shift_cursor},
};

/// Cycle the heading level of the first selected line: plain -> H1 -> H2 -> H3 -> plain
pub(super) fn cycle(chars: &[char], start: usize, end: usize) -> Edit {
    let (block_start, _, lines) = block(chars, start, start);
    let line = lines[0];
    let indent = indent_len(line);
    let rest = &line[indent..];

    let hashes = rest.iter().take_while(|c| **c == '#').count();
    let is_heading = (1..=6).contains(&hashes) && matches!(rest.get(hashes), None | Some(' '));
    let (level, old_prefix) = if is_heading {
        (
            hashes,
            indent + hashes + usize::from(rest.get(hashes) == Some(&' ')),
        )
    } else {
        (0, indent)
    };

    let next = match level {
        0 => 1,
        1 | 2 => level + 1,
        _ => 0,
    };
    let new_marker = if next > 0 {
        format!("{} ", "#".repeat(next))
    } else {
        String::new()
    };

    let replacement = format!(
        "{}{}{}",
        collect(&line[..indent]),
        new_marker,
        collect(&line[old_prefix..])
    );
    let selection = if start == end {
        let col = shift_cursor(start - block_start, old_prefix, indent + new_marker.len());
        (block_start + col, block_start + col)
    } else {
        (block_start, block_start + replacement.chars().count())
    };

    Edit {
        start: block_start,
        end: block_start + line.len(),
        replacement,
        selection,
    }
}
