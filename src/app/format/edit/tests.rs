//! Tests for the pure formatting transformations

use super::*;

// Apply an edit to `text` using character offsets, as the buffer would
fn run(kind: FormatKind, text: &str, selection: (usize, usize)) -> (String, (usize, usize)) {
    let edit = apply(kind, text, selection);
    let chars: Vec<char> = text.chars().collect();
    let mut out: String = chars[..edit.start].iter().collect();
    out.push_str(&edit.replacement);
    out.extend(&chars[edit.end..]);
    (out, edit.selection)
}

// Character-offset selection covering the first occurrence of `needle`
fn sel(text: &str, needle: &str) -> (usize, usize) {
    let byte = text.find(needle).expect("needle not in text");
    let start = text[..byte].chars().count();
    (start, start + needle.chars().count())
}

// The text covered by a selection in the result
fn picked(text: &str, selection: (usize, usize)) -> String {
    text.chars()
        .skip(selection.0)
        .take(selection.1 - selection.0)
        .collect()
}

// -------------------------------------------------------------------------
// Bold / italic
// -------------------------------------------------------------------------

#[test]
fn bold_wraps_the_selection_and_keeps_it_selected() {
    let text = "hello world";
    let (out, s) = run(FormatKind::Bold, text, sel(text, "world"));
    assert_eq!(out, "hello **world**");
    assert_eq!(picked(&out, s), "world");
}

#[test]
fn bold_unwraps_markers_outside_the_selection() {
    let text = "hello **world**";
    let (out, s) = run(FormatKind::Bold, text, sel(text, "world"));
    assert_eq!(out, "hello world");
    assert_eq!(picked(&out, s), "world");
}

#[test]
fn bold_unwraps_markers_inside_the_selection() {
    let text = "hello **world**";
    let (out, s) = run(FormatKind::Bold, text, sel(text, "**world**"));
    assert_eq!(out, "hello world");
    assert_eq!(picked(&out, s), "world");
}

#[test]
fn bold_twice_round_trips() {
    let text = "hello world";
    let (once, s) = run(FormatKind::Bold, text, sel(text, "world"));
    let (twice, _) = run(FormatKind::Bold, &once, s);
    assert_eq!(twice, text);
}

#[test]
fn bold_without_selection_inserts_a_pair_with_the_cursor_between() {
    let (out, s) = run(FormatKind::Bold, "ab", (1, 1));
    assert_eq!(out, "a****b");
    assert_eq!(s, (3, 3));
}

#[test]
fn bold_without_selection_removes_an_empty_pair() {
    let (out, s) = run(FormatKind::Bold, "a****b", (3, 3));
    assert_eq!(out, "ab");
    assert_eq!(s, (1, 1));
}

#[test]
fn inline_formatting_trims_surrounding_whitespace() {
    let (out, s) = run(FormatKind::Bold, "a  hi  b", (1, 7));
    assert_eq!(out, "a  **hi**  b");
    assert_eq!(picked(&out, s), "hi");
}

#[test]
fn whitespace_only_selection_behaves_like_a_cursor() {
    let (out, s) = run(FormatKind::Bold, "a   b", (1, 4));
    assert_eq!(out, "a   ****b");
    assert_eq!(s, (6, 6));
}

#[test]
fn italic_uses_underscores() {
    let text = "some words here";
    let (out, s) = run(FormatKind::Italic, text, sel(text, "words"));
    assert_eq!(out, "some _words_ here");
    assert_eq!(picked(&out, s), "words");
}

#[test]
fn italic_toggles_off() {
    let text = "some _words_ here";
    let (out, _) = run(FormatKind::Italic, text, sel(text, "words"));
    assert_eq!(out, "some words here");
}

#[test]
fn italic_wraps_around_bold() {
    let text = "**x**";
    let (out, _) = run(FormatKind::Italic, text, sel(text, "**x**"));
    assert_eq!(out, "_**x**_");
}

#[test]
fn bold_inside_italic_unwraps_only_the_bold() {
    let text = "_**x**_";
    let (out, _) = run(FormatKind::Bold, text, sel(text, "x"));
    assert_eq!(out, "_x_");
}

#[test]
fn italic_does_not_mistake_double_underscores_for_italic() {
    let text = "__x__";
    let (out, _) = run(FormatKind::Italic, text, sel(text, "x"));
    assert_eq!(out, "___x___");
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

// -------------------------------------------------------------------------
// Lists
// -------------------------------------------------------------------------

#[test]
fn bullets_on_a_cursor_line_keep_the_cursor_in_place() {
    let (out, s) = run(FormatKind::Bullets, "one\ntwo\nthree", (6, 6));
    assert_eq!(out, "one\n- two\nthree");
    assert_eq!(s, (8, 8)); // Still after "tw"
}

#[test]
fn bullets_on_a_blank_line_start_an_item() {
    let (out, s) = run(FormatKind::Bullets, "", (0, 0));
    assert_eq!(out, "- ");
    assert_eq!(s, (2, 2));
}

#[test]
fn bullets_cover_every_selected_line_and_skip_blank_ones() {
    let text = "a\n\nb\nc";
    let (out, s) = run(FormatKind::Bullets, text, (0, text.chars().count()));
    assert_eq!(out, "- a\n\n- b\n- c");
    assert_eq!(s, (0, out.chars().count()));
}

#[test]
fn bullets_toggle_off_when_all_lines_have_them() {
    let (out, _) = run(FormatKind::Bullets, "- a\n- b", (0, 7));
    assert_eq!(out, "a\nb");
}

#[test]
fn bullets_are_added_to_all_lines_when_only_some_have_them() {
    let (out, _) = run(FormatKind::Bullets, "- a\nb", (0, 5));
    assert_eq!(out, "- a\n- b");
}

#[test]
fn bullets_preserve_indentation() {
    let (out, _) = run(FormatKind::Bullets, "  item", (3, 3));
    assert_eq!(out, "  - item");
}

#[test]
fn selection_ending_after_a_newline_excludes_the_next_line() {
    let (out, _) = run(FormatKind::Bullets, "a\nb\nc", (0, 4));
    assert_eq!(out, "- a\n- b\nc");
}

#[test]
fn numbered_lists_count_up_and_skip_blank_lines() {
    let text = "a\n\nb\nc";
    let (out, _) = run(FormatKind::Numbered, text, (0, text.chars().count()));
    assert_eq!(out, "1. a\n\n2. b\n3. c");
}

#[test]
fn numbered_toggle_off_and_renumber() {
    let (out, _) = run(FormatKind::Numbered, "1. a\n2. b", (0, 9));
    assert_eq!(out, "a\nb");
    let (out, _) = run(FormatKind::Numbered, "1. a\nb\n7. c", (0, 11));
    assert_eq!(out, "1. a\n2. b\n3. c");
}

#[test]
fn switching_list_types_converts_instead_of_stacking() {
    let (out, _) = run(FormatKind::Numbered, "- a\n- b", (0, 7));
    assert_eq!(out, "1. a\n2. b");
    let (out, _) = run(FormatKind::Bullets, "1. a\n2. b", (0, 9));
    assert_eq!(out, "- a\n- b");
}

#[test]
fn bold_text_is_not_mistaken_for_a_bullet() {
    let (out, _) = run(FormatKind::Bullets, "**bold** text", (0, 0));
    assert_eq!(out, "- **bold** text");
}

#[test]
fn list_commands_handle_multibyte_text() {
    let (out, _) = run(FormatKind::Bullets, "été\nçà", (0, 6));
    assert_eq!(out, "- été\n- çà");
}

// -------------------------------------------------------------------------
// Links
// -------------------------------------------------------------------------

#[test]
fn link_wraps_the_selection_and_selects_the_url_placeholder() {
    let text = "see docs now";
    let (out, s) = run(FormatKind::Link, text, sel(text, "docs"));
    assert_eq!(out, "see [docs](url) now");
    assert_eq!(picked(&out, s), "url");
}

#[test]
fn link_uses_a_selected_url_as_the_target() {
    let text = "go https://example.com now";
    let (out, s) = run(FormatKind::Link, text, sel(text, "https://example.com"));
    assert_eq!(out, "go [](https://example.com) now");
    assert_eq!(s, (4, 4));
}

#[test]
fn link_without_selection_inserts_a_template() {
    let (out, s) = run(FormatKind::Link, "ab", (1, 1));
    assert_eq!(out, "a[](url)b");
    assert_eq!(s, (2, 2));
}

#[test]
fn link_placeholder_selection_is_correct_after_multibyte_text() {
    let text = "voilà été";
    let (out, s) = run(FormatKind::Link, text, sel(text, "été"));
    assert_eq!(out, "voilà [été](url)");
    assert_eq!(picked(&out, s), "url");
}
