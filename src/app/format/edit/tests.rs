//! Tests for the pure formatting transformations

use super::*;

// Apply an edit to `text` using character offsets, as the buffer would
pub fn apply_edit(text: &str, edit: &Edit) -> (String, (usize, usize)) {
    let chars: Vec<char> = text.chars().collect();
    let mut out: String = chars[..edit.start].iter().collect();
    out.push_str(&edit.replacement);
    out.extend(&chars[edit.end..]);
    (out, edit.selection)
}

// Run a formatting command and apply its edit to `text`
pub fn run(kind: FormatKind, text: &str, selection: (usize, usize)) -> (String, (usize, usize)) {
    run_styled(kind, text, selection, IndentStyle::default())
}

// Like `run`, with an explicit indentation style
pub fn run_styled(
    kind: FormatKind,
    text: &str,
    selection: (usize, usize),
    style: IndentStyle,
) -> (String, (usize, usize)) {
    apply_edit(text, &apply(kind, text, selection, style))
}

// Character-offset selection covering the first occurrence of `needle`
pub fn sel(text: &str, needle: &str) -> (usize, usize) {
    let byte = text.find(needle).expect("needle not in text");
    let start = text[..byte].chars().count();
    (start, start + needle.chars().count())
}

// The text covered by a selection in the result
pub fn picked(text: &str, selection: (usize, usize)) -> String {
    text.chars()
        .skip(selection.0)
        .take(selection.1 - selection.0)
        .collect()
}

#[test]
fn offsets_are_characters_not_bytes() {
    let text = "héllo wörld ✓ done";
    let (out, s) = run(FormatKind::Bold, text, sel(text, "wörld ✓"));
    assert_eq!(out, "héllo **wörld ✓** done");
    assert_eq!(picked(&out, s), "wörld ✓");
}

#[test]
fn out_of_range_and_reversed_selections_are_tolerated() {
    let (out, _) = run(FormatKind::Bold, "abc", (50, 60));
    assert_eq!(out, "abc****");
    let (out, _) = run(FormatKind::Bold, "hello", (5, 0));
    assert_eq!(out, "**hello**");
}

mod continuation;
mod indent;
mod inline;
mod list;
