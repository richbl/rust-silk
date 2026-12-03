//! Tests for the view preference helpers

use super::*;

#[test]
fn labels_match_widths() {
    assert_eq!(INDENT_WIDTHS.len(), INDENT_WIDTH_LABELS.len());
    for (width, label) in INDENT_WIDTHS.iter().zip(INDENT_WIDTH_LABELS) {
        assert!(label.starts_with(&width.to_string()), "{label}");
    }
}

#[test]
fn default_width_is_offered() {
    assert!(INDENT_WIDTHS.contains(&DEFAULT_INDENT_WIDTH));
}

#[test]
fn sanitize_keeps_supported_widths_and_replaces_others() {
    for width in INDENT_WIDTHS {
        assert_eq!(sanitize_indent_width(width), width);
    }
    for width in [0, 1, 3, 5, 16, u32::MAX] {
        assert_eq!(
            sanitize_indent_width(width),
            DEFAULT_INDENT_WIDTH,
            "{width}"
        );
    }
}

#[test]
fn index_and_width_round_trip() {
    for (index, width) in INDENT_WIDTHS.iter().enumerate() {
        let index = u32::try_from(index).expect("small index");
        assert_eq!(indent_width_index(*width), index);
        assert_eq!(indent_width_from_index(index), *width);
    }
}

#[test]
fn unsupported_values_fall_back_to_the_default() {
    let default_index = indent_width_index(DEFAULT_INDENT_WIDTH);

    assert_eq!(indent_width_index(3), default_index);
    assert_eq!(indent_width_from_index(99), DEFAULT_INDENT_WIDTH);
    assert_eq!(indent_width_from_index(u32::MAX), DEFAULT_INDENT_WIDTH);
}

// ---------------------------------------------------------------------
// ViewMode
// ---------------------------------------------------------------------

#[test]
fn view_mode_default_is_both() {
    assert_eq!(ViewMode::default(), ViewMode::Both);
}

#[test]
fn view_mode_parallel_arrays_are_consistent() {
    assert_eq!(ViewMode::ALL.len(), ViewMode::LABELS.len());
    for (i, mode) in ViewMode::ALL.iter().enumerate() {
        assert_eq!(mode.index() as usize, i, "{mode:?} index mismatch");
    }
}

#[test]
fn view_mode_index_round_trip() {
    for mode in ViewMode::ALL {
        assert_eq!(ViewMode::from_index(mode.index()), mode);
    }
}

#[test]
fn view_mode_from_out_of_range_index_falls_back_to_default() {
    for bad in [3, 4, 100, u32::MAX] {
        assert_eq!(ViewMode::from_index(bad), ViewMode::default());
    }
}

#[test]
fn view_mode_visibility_truth_table() {
    // (mode, shows_editor, shows_preview)
    let cases = [
        (ViewMode::EditorOnly, true, false),
        (ViewMode::PreviewOnly, false, true),
        (ViewMode::Both, true, true),
    ];
    for (mode, editor, preview) in cases {
        assert_eq!(mode.shows_editor(), editor, "{mode:?} editor");
        assert_eq!(mode.shows_preview(), preview, "{mode:?} preview");
    }
}

#[test]
fn view_mode_every_variant_shows_something() {
    for mode in ViewMode::ALL {
        assert!(mode.shows_editor() || mode.shows_preview(), "{mode:?}");
    }
}

// ---------------------------------------------------------------------
// ColorScheme
// ---------------------------------------------------------------------

#[test]
fn color_scheme_default_is_system() {
    assert_eq!(ColorScheme::default(), ColorScheme::System);
}

#[test]
fn color_scheme_parallel_arrays_are_consistent() {
    assert_eq!(ColorScheme::ALL.len(), ColorScheme::LABELS.len());
    for (i, scheme) in ColorScheme::ALL.iter().enumerate() {
        assert_eq!(scheme.index() as usize, i, "{scheme:?} index mismatch");
    }
}

#[test]
fn color_scheme_index_round_trip() {
    for scheme in ColorScheme::ALL {
        assert_eq!(ColorScheme::from_index(scheme.index()), scheme);
    }
}

#[test]
fn color_scheme_from_out_of_range_index_falls_back_to_default() {
    for bad in [3, 4, 100, u32::MAX] {
        assert_eq!(ColorScheme::from_index(bad), ColorScheme::default());
    }
}

#[test]
fn color_scheme_maps_to_adw() {
    assert_eq!(ColorScheme::System.to_adw(), adw::ColorScheme::Default);
    assert_eq!(ColorScheme::Light.to_adw(), adw::ColorScheme::ForceLight);
    assert_eq!(ColorScheme::Dark.to_adw(), adw::ColorScheme::ForceDark);
}
