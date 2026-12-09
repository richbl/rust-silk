//! Bold, italic, strikethrough, and inline-code formatting tests

use crate::app::FormatKind;
use crate::app::format::edit::tests::{picked, run, sel};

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
