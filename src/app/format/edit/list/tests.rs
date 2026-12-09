//! Bullet, numbered, and task-list formatting tests

use crate::app::FormatKind;
use crate::app::format::edit::tests::run;

#[test]
fn bullets_on_a_cursor_line_keep_the_cursor_in_place() {
    let (out, s) = run(FormatKind::Bullets, "one\ntwo\nthree", (6, 6));
    assert_eq!(out, "one\n- two\nthree");
    assert_eq!(s, (8, 8));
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
