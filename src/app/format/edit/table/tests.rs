// Tests for Markdown table insertion

use super::*;
use crate::app::format::edit::tests::{apply_edit_to_text, picked};

// Insert a table at the selection, keeping it separated from surrounding Markdown blocks
fn insert_table(
    text: &str,
    selection: (usize, usize),
    rows: usize,
    columns: usize,
) -> (String, (usize, usize)) {
    let chars: Vec<char> = text.chars().collect();
    let edit = insert(
        &chars,
        selection.0.min(selection.1),
        selection.0.max(selection.1),
        rows,
        columns,
    );
    apply_edit_to_text(text, &edit)
}

// Build expected values using the same configuration constants as the
// implementation, without calling the production table-generation function
fn header_text(column: usize) -> String {
    format!("{COLUMN_HEADER} {column}")
}

// Pad a cell with spaces on both sides, for Markdown table formatting
fn padded_cell(content: &str) -> String {
    let padding = " ".repeat(CELL_PADDING);
    format!("{padding}{content}{padding}")
}

// Create a separator cell with the correct number of dashes for the given column header
fn separator_cell(column: usize) -> String {
    let width = header_text(column).chars().count().max(3);
    padded_cell(&"-".repeat(width))
}

// Create an empty cell with the correct width for the given column header
fn empty_cell(column: usize) -> String {
    " ".repeat(padded_cell(&header_text(column)).chars().count())
}

// Build the expected Markdown table for the given number of rows and columns, with placeholder
// content
fn expected_table(rows: usize, columns: usize) -> String {
    let headers = (1..=columns)
        .map(|column| padded_cell(&header_text(column)))
        .collect::<Vec<_>>()
        .join("|");

    let separators = (1..=columns)
        .map(separator_cell)
        .collect::<Vec<_>>()
        .join("|");

    let empty_row = (1..=columns).map(empty_cell).collect::<Vec<_>>().join("|");

    let mut lines = Vec::with_capacity(rows + 2);
    lines.push(format!("|{headers}|"));
    lines.push(format!("|{separators}|"));
    lines.extend((0..rows).map(|_| format!("|{empty_row}|")));

    lines.join("\n")
}

#[test]
fn inserts_a_two_column_table_into_an_empty_document() {
    let (out, selection) = insert_table("", (0, 0), 2, 2);

    assert_eq!(out, expected_table(2, 2));
    assert_eq!(picked(&out, selection), header_text(1));
}

#[test]
fn inserts_requested_dimensions() {
    let (out, selection) = insert_table("", (0, 0), 3, 4);

    assert_eq!(out, expected_table(3, 4));
    assert_eq!(out.lines().count(), 5);
    assert_eq!(picked(&out, selection), header_text(1));
}

#[test]
fn empty_cells_match_the_width_of_their_headers() {
    let (out, _) = insert_table("", (0, 0), 1, 3);
    let mut lines = out.lines();

    let header_cells: Vec<&str> = lines
        .next()
        .unwrap()
        .split('|')
        .filter(|cell| !cell.is_empty())
        .collect();

    let _separator = lines.next().unwrap();

    let empty_cells: Vec<&str> = lines
        .next()
        .unwrap()
        .split('|')
        .filter(|cell| !cell.is_empty())
        .collect();

    assert_eq!(header_cells.len(), 3);
    assert_eq!(empty_cells.len(), 3);

    for (header, empty) in header_cells.iter().zip(empty_cells.iter()) {
        assert_eq!(header.chars().count(), empty.chars().count());
    }
}

#[test]
fn inserts_block_separators_inside_a_paragraph() {
    let (out, _) = insert_table("before after", (6, 6), 1, 2);

    assert_eq!(out, format!("before\n\n{}\n\nafter", expected_table(1, 2)));
}

#[test]
fn replaces_selected_text_and_consumes_adjacent_spaces() {
    let text = "before replace me after";
    let start = text.find("replace me").unwrap();
    let selection = (start, start + "replace me".len());
    let (out, _) = insert_table(text, selection, 1, 1);

    assert_eq!(out, format!("before\n\n{}\n\nafter", expected_table(1, 1)));
}

#[test]
fn reuses_existing_blank_lines_around_the_table() {
    let (out, _) = insert_table("before\n\nafter", (8, 8), 1, 1);

    assert_eq!(out, format!("before\n\n{}\n\nafter", expected_table(1, 1)));
}

#[test]
fn inserts_at_document_boundaries_without_unnecessary_newlines() {
    let table = expected_table(1, 1);

    let (at_start, _) = insert_table("after", (0, 0), 1, 1);
    assert!(at_start.starts_with(&table));
    assert!(at_start.ends_with("\n\nafter"));

    let (at_end, _) = insert_table("before", (6, 6), 1, 1);
    assert_eq!(at_end, format!("before\n\n{table}"));
}

#[test]
fn clamps_dimensions_to_supported_limits() {
    let (out, _) = insert_table("", (0, 0), 0, 0);
    assert_eq!(out, expected_table(MIN_ROWS, MIN_COLUMNS));

    let (out, _) = insert_table("", (0, 0), usize::MAX, usize::MAX);
    assert_eq!(out, expected_table(MAX_ROWS, MAX_COLUMNS));
    assert_eq!(out.lines().count(), MAX_ROWS + 2);
}

#[test]
fn cursor_offsets_are_character_based_for_multibyte_surrounding_text() {
    let text = "été après";
    let cursor = "été ".chars().count();
    let (out, selection) = insert_table(text, (cursor, cursor), 1, 2);

    assert_eq!(picked(&out, selection), header_text(1));
    assert!(out.starts_with(&format!("été\n\n{}", expected_table(1, 2))));
    assert!(out.ends_with("\n\naprès"));
}
