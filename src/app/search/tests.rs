//! Tests for the pure parts of search and replace

use super::*;

#[test]
fn no_search_text_shows_nothing() {
    assert_eq!(status_text(false, false, 5, 2), "");
    assert_eq!(status_text(false, true, -1, 0), "");
}

#[test]
fn an_invalid_expression_wins_over_counts() {
    assert_eq!(status_text(true, true, 0, 0), "Invalid expression");
    assert_eq!(status_text(true, true, 7, 3), "Invalid expression");
}

#[test]
fn counting_in_progress_shows_an_ellipsis() {
    assert_eq!(status_text(true, false, -1, -1), "…");
}

#[test]
fn no_matches_is_reported() {
    assert_eq!(status_text(true, false, 0, 0), "No matches");
}

#[test]
fn the_position_of_the_selected_match_is_shown() {
    assert_eq!(status_text(true, false, 12, 3), "3 of 12");
    assert_eq!(status_text(true, false, 1, 1), "1 of 1");
}

#[test]
fn an_unselected_match_set_shows_just_the_count() {
    assert_eq!(status_text(true, false, 1, 0), "1 match");
    assert_eq!(status_text(true, false, 12, 0), "12 matches");
    assert_eq!(status_text(true, false, 12, -1), "12 matches");
}

#[test]
fn every_action_name_is_in_the_window_group() {
    for action in ACTIONS {
        assert!(action.starts_with("win."), "{action}");
    }
}
