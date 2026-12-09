//! Inline Markdown marker transformations

use super::{
    Edit,
    line::{collect, trim_selection},
};

/// Wrap or unwrap the selection in `marker`; with no selection, insert (or remove) an empty pair
pub(super) fn toggle(chars: &[char], start: usize, end: usize, marker: &str) -> Edit {
    let marker: Vec<char> = marker.chars().collect();
    let n = marker.len();
    let (start, end) = trim_selection(chars, start, end);

    if start == end {
        return toggle_empty(chars, start, &marker);
    }

    if let Some(edit) = unwrap(chars, start, end, &marker) {
        return edit;
    }

    Edit {
        start,
        end,
        replacement: format!(
            "{}{}{}",
            collect(&marker),
            collect(&chars[start..end]),
            collect(&marker)
        ),
        selection: (start + n, end + n),
    }
}

fn at(chars: &[char], pos: usize, pattern: &[char]) -> bool {
    chars
        .get(pos..pos + pattern.len())
        .is_some_and(|window| window == pattern)
}

/// Toggle an inline marker pair when the cursor has no selected text
fn toggle_empty(chars: &[char], position: usize, marker: &[char]) -> Edit {
    let n = marker.len();
    let inside_empty_pair = position
        .checked_sub(n)
        .is_some_and(|p| at(chars, p, marker) && at(chars, position, marker));

    if inside_empty_pair {
        Edit {
            start: position - n,
            end: position + n,
            replacement: String::new(),
            selection: (position - n, position - n),
        }
    } else {
        Edit {
            start: position,
            end: position,
            replacement: collect(marker).repeat(2),
            selection: (position + n, position + n),
        }
    }
}

/// Remove inline markers outside or inside the selection, if present
fn unwrap(chars: &[char], start: usize, end: usize, marker: &[char]) -> Option<Edit> {
    unwrap_outside(chars, start, end, marker).or_else(|| unwrap_inside(chars, start, end, marker))
}

// Check for unambiguous markers outside the selection, and remove them if present
fn unwrap_outside(chars: &[char], start: usize, end: usize, marker: &[char]) -> Option<Edit> {
    let n = marker.len();
    let marker_start = start.checked_sub(n)?;

    if !at(chars, marker_start, marker) || !at(chars, end, marker) {
        return None;
    }
    if !outside_markers_are_unambiguous(chars, marker_start, end, n, marker) {
        return None;
    }

    Some(Edit {
        start: marker_start,
        end: end + n,
        replacement: collect(&chars[start..end]),
        selection: (marker_start, end - n),
    })
}

// Check for unambiguous markers inside the selection, and remove them if present
fn unwrap_inside(chars: &[char], start: usize, end: usize, marker: &[char]) -> Option<Edit> {
    let n = marker.len();

    if end - start < 2 * n {
        return None;
    }
    if !at(chars, start, marker) || !at(chars, end - n, marker) {
        return None;
    }
    if !inside_markers_are_unambiguous(chars, start, end, n, marker) {
        return None;
    }

    Some(Edit {
        start,
        end,
        replacement: collect(&chars[start + n..end - n]),
        selection: (start, end - 2 * n),
    })
}

// Check that the markers outside the selection are unambiguous (not part of a larger marker)
fn outside_markers_are_unambiguous(
    chars: &[char],
    marker_start: usize,
    end: usize,
    n: usize,
    marker: &[char],
) -> bool {
    n != 1
        || (!has_marker_before(chars, marker_start, marker)
            && !has_marker_after(chars, end + n, marker))
}

// Check that the markers inside the selection are unambiguous (not part of a larger marker)
fn inside_markers_are_unambiguous(
    chars: &[char],
    start: usize,
    end: usize,
    n: usize,
    marker: &[char],
) -> bool {
    n != 1
        || (!has_marker_after(chars, start + n, marker)
            && !has_marker_before(chars, end - n, marker))
}

// Check for a marker immediately before the given position
fn has_marker_before(chars: &[char], pos: usize, marker: &[char]) -> bool {
    pos.checked_sub(1)
        .is_some_and(|i| chars.get(i) == Some(&marker[0]))
}

// Check for a marker immediately after the given position
fn has_marker_after(chars: &[char], pos: usize, marker: &[char]) -> bool {
    chars.get(pos) == Some(&marker[0])
}

#[cfg(test)]
mod tests;
