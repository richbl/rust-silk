//! Tests for the pure formatting transformations

use super::*;

// Apply an edit to `text` using character offsets, as the buffer would
fn run(kind: FormatKind, text: &str, selection: (usize, usize)) -> (String, (usize, usize)) {
    run_styled(kind, text, selection, IndentStyle::default())
}

// Like `run`, with an explicit indentation style
fn run_styled(
    kind: FormatKind,
    text: &str,
    selection: (usize, usize),
    style: IndentStyle,
) -> (String, (usize, usize)) {
    let edit = apply(kind, text, selection, style);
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

// -------------------------------------------------------------------------
// Strikethrough / inline code
// -------------------------------------------------------------------------

#[test]
fn strikethrough_wraps_and_unwraps() {
    let text = "old price";
    let (out, s) = run(FormatKind::Strikethrough, text, sel(text, "old"));
    assert_eq!(out, "~~old~~ price");
    assert_eq!(picked(&out, s), "old");

    let (back, _) = run(FormatKind::Strikethrough, &out, s);
    assert_eq!(back, text);
}

#[test]
fn strikethrough_without_selection_inserts_a_pair() {
    let (out, s) = run(FormatKind::Strikethrough, "ab", (1, 1));
    assert_eq!(out, "a~~~~b");
    assert_eq!(s, (3, 3));
}

#[test]
fn code_wraps_with_backticks_and_round_trips() {
    let text = "run cargo build now";
    let (out, s) = run(FormatKind::Code, text, sel(text, "cargo build"));
    assert_eq!(out, "run `cargo build` now");
    assert_eq!(picked(&out, s), "cargo build");

    let (back, _) = run(FormatKind::Code, &out, s);
    assert_eq!(back, text);
}

#[test]
fn code_does_not_mistake_a_double_backtick_span_for_a_single_one() {
    let text = "``x``";
    let (out, _) = run(FormatKind::Code, text, sel(text, "x"));
    assert_eq!(out, "```x```");
}

// -------------------------------------------------------------------------
// Task lists
// -------------------------------------------------------------------------

#[test]
fn tasks_add_unchecked_checkboxes_and_skip_blank_lines() {
    let text = "a\n\nb";
    let (out, _) = run(FormatKind::Tasks, text, (0, text.chars().count()));
    assert_eq!(out, "- [ ] a\n\n- [ ] b");
}

#[test]
fn tasks_toggle_off_whether_checked_or_not() {
    let (out, _) = run(FormatKind::Tasks, "- [ ] a\n- [x] b", (0, 15));
    assert_eq!(out, "a\nb");
}

#[test]
fn tasks_keep_the_state_of_existing_tasks_in_a_mixed_selection() {
    let (out, _) = run(FormatKind::Tasks, "- [x] done\ntodo", (0, 15));
    assert_eq!(out, "- [x] done\n- [ ] todo");
}

#[test]
fn tasks_convert_from_bullets_and_numbers() {
    let (out, _) = run(FormatKind::Tasks, "- a\n- b", (0, 7));
    assert_eq!(out, "- [ ] a\n- [ ] b");
    let (out, _) = run(FormatKind::Tasks, "1. a", (0, 4));
    assert_eq!(out, "- [ ] a");
}

#[test]
fn bullets_turn_tasks_back_into_plain_bullets() {
    let (out, _) = run(FormatKind::Bullets, "- [ ] a\n- [x] b", (0, 15));
    assert_eq!(out, "- a\n- b");
}

#[test]
fn tasks_on_a_blank_line_start_an_item_with_the_cursor_after_it() {
    let (out, s) = run(FormatKind::Tasks, "", (0, 0));
    assert_eq!(out, "- [ ] ");
    assert_eq!(s, (6, 6));
}

// -------------------------------------------------------------------------
// Block quotes
// -------------------------------------------------------------------------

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

// -------------------------------------------------------------------------
// Headings
// -------------------------------------------------------------------------

#[test]
fn heading_cycles_through_three_levels_and_back_to_plain() {
    let mut text = "Title".to_owned();
    let mut seen = Vec::new();

    for _ in 0..4 {
        let (out, _) = run(FormatKind::Heading, &text, (2, 2));
        seen.push(out.clone());
        text = out;
    }

    assert_eq!(seen, ["# Title", "## Title", "### Title", "Title"]);
}

#[test]
fn heading_keeps_the_cursor_on_the_same_text() {
    let (out, s) = run(FormatKind::Heading, "Title", (2, 2));
    assert_eq!(out, "# Title");
    assert_eq!(s, (4, 4)); // Still after "Ti"

    let (out, s) = run(FormatKind::Heading, &out, s);
    assert_eq!(out, "## Title");
    assert_eq!(s, (5, 5));
}

#[test]
fn heading_only_changes_the_first_selected_line() {
    let text = "one\ntwo";
    let (out, s) = run(FormatKind::Heading, text, (0, text.chars().count()));
    assert_eq!(out, "# one\ntwo");
    assert_eq!(picked(&out, s), "# one");
}

#[test]
fn heading_deeper_than_three_returns_to_plain() {
    let (out, _) = run(FormatKind::Heading, "#### Deep", (0, 0));
    assert_eq!(out, "Deep");
}

#[test]
fn heading_ignores_hashes_that_are_not_headings() {
    let (out, _) = run(FormatKind::Heading, "#hashtag", (0, 0));
    assert_eq!(out, "# #hashtag");
}

#[test]
fn heading_on_a_blank_line_starts_a_heading() {
    let (out, s) = run(FormatKind::Heading, "", (0, 0));
    assert_eq!(out, "# ");
    assert_eq!(s, (2, 2));
}

#[test]
fn heading_works_on_multibyte_text() {
    let (out, s) = run(FormatKind::Heading, "intro\nété", (8, 8));
    assert_eq!(out, "intro\n# été");
    assert_eq!(s, (10, 10));
}

// -------------------------------------------------------------------------
// Enter: list and quote continuation
// -------------------------------------------------------------------------

// Apply `continue_line` with the cursor at `cursor`, returning the new text and cursor
fn enter(text: &str, cursor: usize) -> Option<(String, usize)> {
    let edit = continue_line(text, cursor)?;
    let chars: Vec<char> = text.chars().collect();
    let mut out: String = chars[..edit.start].iter().collect();
    out.push_str(&edit.replacement);
    out.extend(&chars[edit.end..]);
    assert_eq!(edit.selection.0, edit.selection.1, "Enter leaves a plain cursor");
    Some((out, edit.selection.0))
}

// Cursor offset at the end of `text`
fn end(text: &str) -> usize {
    text.chars().count()
}

#[test]
fn enter_continues_bullets_with_the_same_marker() {
    for marker in ["-", "*", "+"] {
        let text = format!("{marker} apple");
        let (out, cursor) = enter(&text, end(&text)).expect("continues");
        assert_eq!(out, format!("{marker} apple\n{marker} "));
        assert_eq!(cursor, end(&out));
    }
}

#[test]
fn enter_counts_up_numbered_items() {
    assert_eq!(enter("1. a", 4), Some(("1. a\n2. ".to_owned(), 8)));
    assert_eq!(enter("9. a", 4), Some(("9. a\n10. ".to_owned(), 9)));
    assert_eq!(enter("3) a", 4), Some(("3) a\n4) ".to_owned(), 8)));
}

#[test]
fn enter_starts_new_tasks_unchecked() {
    let text = "- [x] done";
    let (out, _) = enter(text, end(text)).expect("continues");
    assert_eq!(out, "- [x] done\n- [ ] ");
}

#[test]
fn enter_keeps_the_nesting_level() {
    let text = "  - nested";
    let (out, _) = enter(text, end(text)).expect("continues");
    assert_eq!(out, "  - nested\n  - ");
}

#[test]
fn enter_on_an_empty_item_ends_the_list() {
    for text in ["- ", "1. ", "- [ ] ", "  - ", "-   "] {
        assert_eq!(enter(text, end(text)), Some((String::new(), 0)), "{text:?}");
    }

    let (out, cursor) = enter("text\n- ", 7).expect("ends");
    assert_eq!(out, "text\n");
    assert_eq!(cursor, 5);
}

#[test]
fn enter_continues_block_quotes() {
    let text = "> quote";
    let (out, _) = enter(text, end(text)).expect("continues");
    assert_eq!(out, "> quote\n> ");

    let text = "> > deep";
    let (out, _) = enter(text, end(text)).expect("continues");
    assert_eq!(out, "> > deep\n> > ");
}

#[test]
fn enter_on_an_empty_quote_line_ends_the_quote() {
    assert_eq!(enter("> ", 2), Some((String::new(), 0)));
}

#[test]
fn enter_continues_a_list_inside_a_quote_and_ends_it_in_two_steps() {
    let text = "> - item";
    let (out, _) = enter(text, end(text)).expect("continues");
    assert_eq!(out, "> - item\n> - ");

    // An empty item inside a quote drops the list marker but keeps the quote
    assert_eq!(enter("> - ", 4), Some(("> ".to_owned(), 2)));
}

#[test]
fn enter_in_the_middle_of_an_item_moves_the_rest_to_the_new_item() {
    let (out, cursor) = enter("- abcd", 4).expect("continues");
    assert_eq!(out, "- ab\n- cd");
    assert_eq!(cursor, 7);
}

#[test]
fn enter_works_on_any_line_of_a_document() {
    let (out, cursor) = enter("- a\n- b", 3).expect("continues");
    assert_eq!(out, "- a\n- \n- b");
    assert_eq!(cursor, 6);
}

#[test]
fn enter_is_left_alone_outside_lists_and_inside_markers() {
    assert_eq!(enter("plain text", 10), None);
    assert_eq!(enter("", 0), None);
    assert_eq!(enter("- a", 0), None); // Before the marker
    assert_eq!(enter("- a", 1), None); // Inside the marker
    assert_eq!(enter("**bold** text", 13), None);
}

#[test]
fn enter_handles_tight_quotes_and_multibyte_text() {
    assert_eq!(enter(">tight", 6), Some((">tight\n>".to_owned(), 8)));

    let text = "- été";
    let (out, cursor) = enter(text, end(text)).expect("continues");
    assert_eq!(out, "- été\n- ");
    assert_eq!(cursor, end(&out));
}

// -------------------------------------------------------------------------
// Indent / unindent
// -------------------------------------------------------------------------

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
