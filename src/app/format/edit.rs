//! Pure Markdown formatting transformations (no GTK)
//!
//! Every offset in this module is a *character* offset (Unicode scalar values), which is what
//! `gtk::TextIter::offset()` reports

/// A formatting command available from the toolbar and keyboard shortcuts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatKind {
    Bold,
    Italic,
    Bullets,
    Numbered,
    Link,
}

impl FormatKind {
    pub const ALL: [Self; 5] = [
        Self::Bold,
        Self::Italic,
        Self::Bullets,
        Self::Numbered,
        Self::Link,
    ];
}

/// One text replacement, plus the selection to restore once it has been applied
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// First character replaced
    pub start: usize,
    /// One past the last character replaced
    pub end: usize,
    pub replacement: String,
    /// `(from, to)` selection in the *resulting* text (equal values mean a plain cursor)
    pub selection: (usize, usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListKind {
    Bullet,
    Numbered,
}

const BOLD_MARKER: &str = "**";
const ITALIC_MARKER: &str = "_";
const URL_PLACEHOLDER: &str = "url";

/// Compute the edit for `kind` given the document text and the current selection
pub fn apply(kind: FormatKind, text: &str, selection: (usize, usize)) -> Edit {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let start = selection.0.min(selection.1).min(len);
    let end = selection.0.max(selection.1).min(len);

    match kind {
        FormatKind::Bold => toggle_inline(&chars, start, end, BOLD_MARKER),
        FormatKind::Italic => toggle_inline(&chars, start, end, ITALIC_MARKER),
        FormatKind::Bullets => toggle_list(&chars, start, end, ListKind::Bullet),
        FormatKind::Numbered => toggle_list(&chars, start, end, ListKind::Numbered),
        FormatKind::Link => insert_link(&chars, start, end),
    }
}

// Does `pattern` occur in `chars` starting at `pos`?
fn at(chars: &[char], pos: usize, pattern: &[char]) -> bool {
    chars
        .get(pos..pos + pattern.len())
        .is_some_and(|window| window == pattern)
}

// Shrink a selection so it excludes leading and trailing whitespace
fn trim_selection(chars: &[char], mut start: usize, mut end: usize) -> (usize, usize) {
    while start < end && chars[start].is_whitespace() {
        start += 1;
    }
    while end > start && chars[end - 1].is_whitespace() {
        end -= 1;
    }
    (start, end)
}

fn collect(chars: &[char]) -> String {
    chars.iter().collect()
}

// Wrap or unwrap the selection in `marker`; with no selection, insert (or remove) an empty pair
fn toggle_inline(chars: &[char], start: usize, end: usize, marker: &str) -> Edit {
    let marker: Vec<char> = marker.chars().collect();
    let n = marker.len();
    let (s, e) = trim_selection(chars, start, end);

    if s == e {
        return toggle_empty_inline(chars, s, &marker);
    }

    if let Some(edit) = unwrap_inline(chars, s, e, &marker) {
        return edit;
    }

    Edit {
        start: s,
        end: e,
        replacement: format!(
            "{}{}{}",
            collect(&marker),
            collect(&chars[s..e]),
            collect(&marker)
        ),
        selection: (s + n, e + n),
    }
}

// Toggle an inline marker pair when the cursor has no selected text
fn toggle_empty_inline(chars: &[char], position: usize, marker: &[char]) -> Edit {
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

// Remove inline markers outside or inside the selection, if present
fn unwrap_inline(chars: &[char], start: usize, end: usize, marker: &[char]) -> Option<Edit> {
    unwrap_outside_inline(chars, start, end, marker)
        .or_else(|| unwrap_inside_inline(chars, start, end, marker))
}

fn unwrap_outside_inline(
    chars: &[char],
    start: usize,
    end: usize,
    marker: &[char],
) -> Option<Edit> {
    let n = marker.len();
    let p = start.checked_sub(n)?;

    if !at(chars, p, marker) || !at(chars, end, marker) {
        return None;
    }
    if !outside_markers_are_unambiguous(chars, p, end, n, marker) {
        return None;
    }

    Some(Edit {
        start: p,
        end: end + n,
        replacement: collect(&chars[start..end]),
        selection: (p, end - n),
    })
}

fn unwrap_inside_inline(chars: &[char], start: usize, end: usize, marker: &[char]) -> Option<Edit> {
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

fn has_marker_before(chars: &[char], pos: usize, marker: &[char]) -> bool {
    pos.checked_sub(1)
        .is_some_and(|i| chars.get(i) == Some(&marker[0]))
}

fn has_marker_after(chars: &[char], pos: usize, marker: &[char]) -> bool {
    chars.get(pos) == Some(&marker[0])
}

// Split a line into its indent length and any list marker (kind, marker length in characters)
fn parse_prefix(line: &[char]) -> (usize, Option<(ListKind, usize)>) {
    let indent = line
        .iter()
        .take_while(|c| **c == ' ' || **c == '\t')
        .count();
    let rest = &line[indent..];

    if rest.len() >= 2 && matches!(rest[0], '-' | '*' | '+') && rest[1] == ' ' {
        return (indent, Some((ListKind::Bullet, 2)));
    }

    let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    if (1..=9).contains(&digits)
        && rest.len() > digits + 1
        && matches!(rest[digits], '.' | ')')
        && rest[digits + 1] == ' '
    {
        return (indent, Some((ListKind::Numbered, digits + 2)));
    }

    (indent, None)
}

// Find the block boundaries touched by a list formatting command
fn list_block(chars: &[char], start: usize, end: usize) -> (usize, usize, Vec<&[char]>) {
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

fn list_targets(lines: &[&[char]]) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.iter().any(|c| !c.is_whitespace()))
        .map(|(i, _)| i)
        .collect()
}

fn list_marker(kind: ListKind, number: &mut usize) -> String {
    match kind {
        ListKind::Bullet => "- ".to_owned(),
        ListKind::Numbered => {
            let marker = format!("{number}. ");
            *number += 1;
            marker
        }
    }
}

// Rebuild the touched lines and calculate the cursor position in the rebuilt block
fn rebuild_list_lines(
    lines: &[&[char]],
    targets: &[usize],
    kind: ListKind,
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

        let (indent, marker) = parse_prefix(line);
        let old_prefix = indent + marker.map_or(0, |(_, len)| len);
        let new_marker = if remove {
            String::new()
        } else {
            list_marker(kind, &mut number)
        };
        let indent_text = collect(&line[..indent]);
        let new_prefix = indent + new_marker.chars().count();

        if let Some(col) = cursor {
            cursor_col = if col >= old_prefix {
                col - old_prefix + new_prefix
            } else {
                new_prefix
            };
        }

        rebuilt.push(format!(
            "{indent_text}{new_marker}{}",
            collect(&line[old_prefix..])
        ));
    }

    (rebuilt.join("\n"), cursor_col)
}

// Add, convert or remove a list marker on every (non-blank) line touched by the selection
fn toggle_list(chars: &[char], start: usize, end: usize, kind: ListKind) -> Edit {
    let (block_start, block_end, lines) = list_block(chars, start, end);
    let mut targets = list_targets(&lines);

    if targets.is_empty() {
        if lines.len() > 1 {
            return Edit {
                start,
                end: start,
                replacement: String::new(),
                selection: (start, end),
            };
        }
        targets.push(0);
    }

    let remove = targets
        .iter()
        .all(|&i| matches!(parse_prefix(lines[i]), (_, Some((k, _))) if k == kind));
    let cursor = (start == end).then(|| start - block_start);
    let (replacement, cursor_col) = rebuild_list_lines(&lines, &targets, kind, remove, cursor);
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

// Is this text a bare web address?
fn looks_like_url(text: &str) -> bool {
    (text.starts_with("http://") || text.starts_with("https://"))
        && !text.chars().any(char::is_whitespace)
}

// Turn the selection into a link: selected text becomes the label (URL slot selected for typing),
// while a selected URL becomes the target (cursor placed in the empty label)
fn insert_link(chars: &[char], start: usize, end: usize) -> Edit {
    let (s, e) = trim_selection(chars, start, end);

    if s == e {
        return Edit {
            start: s,
            end: s,
            replacement: format!("[]({URL_PLACEHOLDER})"),
            selection: (s + 1, s + 1),
        };
    }

    let text = collect(&chars[s..e]);

    if looks_like_url(&text) {
        return Edit {
            start: s,
            end: e,
            replacement: format!("[]({text})"),
            selection: (s + 1, s + 1),
        };
    }

    let url_start = s + 1 + text.chars().count() + 2;
    Edit {
        start: s,
        end: e,
        replacement: format!("[{text}]({URL_PLACEHOLDER})"),
        selection: (url_start, url_start + URL_PLACEHOLDER.len()),
    }
}

#[cfg(test)]
mod tests;
