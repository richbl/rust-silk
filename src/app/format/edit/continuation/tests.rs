//! Enter-key continuation tests for lists and block quotes

use super::super::continue_line;
use crate::app::format::edit::tests::apply_edit_to_text;

fn enter(text: &str, cursor: usize) -> Option<(String, usize)> {
    let edit = continue_line(text, cursor)?;
    let (out, selection) = apply_edit_to_text(text, &edit);
    assert_eq!(selection.0, selection.1, "Enter leaves a plain cursor");
    Some((out, selection.0))
}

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
    assert_eq!(enter("- a", 0), None);
    assert_eq!(enter("- a", 1), None);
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
