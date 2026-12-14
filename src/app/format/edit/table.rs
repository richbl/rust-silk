//! Markdown table insertion

use super::Edit;

// Constants for table generation, shared with the tests
const MIN_ROWS: usize = 1;
const MAX_ROWS: usize = 20;
const MIN_COLUMNS: usize = 1;
const MAX_COLUMNS: usize = 10;
const COLUMN_HEADER: &str = "Column";
const CELL_PADDING: usize = 2;

/// Insert a table at the selection, keeping it separated from surrounding Markdown blocks.
/// `rows` counts data rows and does not include the header row.
pub(super) fn insert(
    chars: &[char],
    start: usize,
    end: usize,
    rows: usize,
    columns: usize,
) -> Edit {
    let rows = rows.clamp(MIN_ROWS, MAX_ROWS);
    let columns = columns.clamp(MIN_COLUMNS, MAX_COLUMNS);

    // Horizontal whitespace immediately surrounding the insertion point belongs to the
    // paragraph being split, not to either side of the new block
    let mut start = start;
    let mut end = end;
    while start > 0 && matches!(chars[start - 1], ' ' | '\t') {
        start -= 1;
    }
    while end < chars.len() && matches!(chars[end], ' ' | '\t') {
        end += 1;
    }

    let prefix = &chars[..start];
    let suffix = &chars[end..];
    let leading = leading_separator(prefix);
    let trailing = trailing_separator(suffix);
    let table = markdown_table(rows, columns);

    let first_header = format!("{COLUMN_HEADER} 1");
    let header_start = start + leading.chars().count() + 1 + CELL_PADDING;
    let header_end = header_start + first_header.chars().count();

    let replacement = format!("{leading}{table}{trailing}");

    Edit {
        start,
        end,
        replacement,
        selection: (header_start, header_end),
    }
}

// Add exactly enough newlines to separate the inserted block from the preceding content
fn leading_separator(prefix: &[char]) -> &'static str {
    match prefix.last() {
        None => "",
        Some('\n') if prefix.len() >= 2 && prefix[prefix.len() - 2] == '\n' => "",
        Some('\n') => "\n",
        Some(_) => "\n\n",
    }
}

// Add exactly enough newlines to separate the inserted block from the following content
fn trailing_separator(suffix: &[char]) -> &'static str {
    match suffix {
        [] | ['\n', '\n', ..] => "",
        ['\n', ..] => "\n",
        _ => "\n\n",
    }
}

// Generate a Markdown table with the given number of rows and columns, with placeholder content
fn markdown_table(rows: usize, columns: usize) -> String {
    let headers: Vec<String> = (1..=columns)
        .map(|column| format!("{COLUMN_HEADER} {column}"))
        .collect();

    let header_cells: Vec<String> = headers
        .iter()
        .map(|header| {
            format!(
                "{padding}{header}{padding}",
                padding = " ".repeat(CELL_PADDING),
            )
        })
        .collect();

    let separator_cells: Vec<String> = headers
        .iter()
        .map(|header| {
            let width = header.chars().count().max(3);

            format!(
                "{padding}{dashes}{padding}",
                padding = " ".repeat(CELL_PADDING),
                dashes = "-".repeat(width),
            )
        })
        .collect();

    let empty_cells: Vec<String> = header_cells
        .iter()
        .map(|header| " ".repeat(header.chars().count()))
        .collect();

    let mut lines = Vec::with_capacity(rows + 2);

    lines.push(format!("|{}|", header_cells.join("|")));
    lines.push(format!("|{}|", separator_cells.join("|")));

    let empty_row = format!("|{}|", empty_cells.join("|"));

    lines.extend((0..rows).map(|_| empty_row.clone()));

    lines.join("\n")
}

#[cfg(test)]
mod tests;
