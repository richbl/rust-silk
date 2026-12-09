//! Indent and outdent formatting tests
//!

use crate::app::FormatKind;
use crate::app::format::IndentStyle;
use crate::app::format::edit::tests::{run, run_styled, sel};

const TABS: IndentStyle = IndentStyle {
    spaces: false,
    width: 4,
};

const TWO: IndentStyle = IndentStyle {
    spaces: true,
    width: 2,
};

#[test]
fn indent_adds_one_level_and_moves_the_cursor_with_the_text() {
    let (out, s) = run(FormatKind::Indent, "- item", (4, 4));
    assert_eq!(out, "    - item");
    assert_eq!(s, (8, 8));
}

#[test]
fn indent_follows_the_style_in_use() {
    let (out, _) = run_styled(FormatKind::Indent, "- a", (0, 0), TABS);
    assert_eq!(out, "\t- a");

    let (out, _) = run_styled(FormatKind::Indent, "- a", (0, 0), TWO);
    assert_eq!(out, "  - a");
}

#[test]
fn indent_covers_every_selected_line_and_skips_blank_ones() {
    let text = "a\n\nb";
    let (out, s) = run(FormatKind::Indent, text, (0, text.chars().count()));
    assert_eq!(out, "    a\n\n    b");
    assert_eq!(s, (0, out.chars().count()));
}

#[test]
fn indent_on_a_blank_line_inserts_one_level() {
    let (out, s) = run(FormatKind::Indent, "", (0, 0));
    assert_eq!(out, "    ");
    assert_eq!(s, (4, 4));
}

#[test]
fn indent_brings_the_nested_items_of_a_list_item_along() {
    let text = "- a\n  - b\n    - c\n- d";
    let (out, _) = run_styled(FormatKind::Indent, text, (0, 0), TWO);
    assert_eq!(out, "  - a\n    - b\n      - c\n- d");
}

#[test]
fn indent_includes_the_children_of_the_last_selected_item() {
    let text = "- a\n- b\n  - c\n- d";
    let (out, _) = run_styled(FormatKind::Indent, text, sel(text, "- b"), TWO);
    assert_eq!(out, "- a\n  - b\n    - c\n- d");
}

#[test]
fn indent_stops_at_a_blank_line_or_a_sibling() {
    let text = "- a\n  - b\n\n  - c";
    let (out, _) = run_styled(FormatKind::Indent, text, (0, 0), TWO);
    assert_eq!(out, "  - a\n    - b\n\n  - c");
}

#[test]
fn indent_does_not_drag_the_lines_after_a_plain_paragraph() {
    let text = "para\n  more";
    let (out, _) = run(FormatKind::Indent, text, (0, 0));
    assert_eq!(out, "    para\n  more");
}

#[test]
fn indent_counts_a_tab_as_one_level_when_finding_children() {
    let text = "- a\n\t- b";
    let (out, _) = run_styled(FormatKind::Indent, text, (0, 0), TABS);
    assert_eq!(out, "\t- a\n\t\t- b");
}

#[test]
fn outdent_removes_one_level_and_keeps_the_cursor_on_the_same_text() {
    let (out, s) = run(FormatKind::Outdent, "    - item", (8, 8));
    assert_eq!(out, "- item");
    assert_eq!(s, (4, 4));
}

#[test]
fn outdent_removes_at_most_one_level() {
    let (out, _) = run(FormatKind::Outdent, "        - a", (0, 0));
    assert_eq!(out, "    - a");

    let (out, _) = run(FormatKind::Outdent, "  - a", (0, 0));
    assert_eq!(out, "- a");
}

#[test]
fn outdent_removes_a_tab_whatever_the_style() {
    let (out, _) = run(FormatKind::Outdent, "\t- a", (0, 0));
    assert_eq!(out, "- a");
}

#[test]
fn outdent_brings_nested_items_along() {
    let text = "    - a\n      - b\n- c";
    let (out, _) = run(FormatKind::Outdent, text, (0, 0));
    assert_eq!(out, "- a\n  - b\n- c");
}

#[test]
fn outdent_with_nothing_to_remove_changes_nothing() {
    let (out, s) = run(FormatKind::Outdent, "- a\nb", (0, 5));
    assert_eq!(out, "- a\nb");
    assert_eq!(s, (0, 5));
}

#[test]
fn indent_and_outdent_are_inverses() {
    let text = "- a\n  - b\n- c";
    let (indented, s) = run(FormatKind::Indent, text, (0, 0));
    let (back, _) = run(FormatKind::Outdent, &indented, s);
    assert_eq!(back, text);
}

#[test]
fn indent_handles_multibyte_text() {
    let (out, s) = run(FormatKind::Indent, "- été", (5, 5));
    assert_eq!(out, "    - été");
    assert_eq!(s, (9, 9));
}
