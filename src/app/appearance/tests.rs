//! Tests for the visual appearance of the app, including the editor and formatting toolbar

use super::*;
use crate::settings::PaneBackground;
use crate::settings::{ColorScheme, ViewMode, WindowSettings};

// ---------------------------------------------------------------------
// interface effects
// ---------------------------------------------------------------------

#[test]
fn identical_settings_need_no_effects() {
    let s = Settings::default();
    assert_eq!(Effects::between(&s, &s), Effects::default());
}

#[test]
fn view_mode_change_needs_no_effects() {
    let old = Settings::default();
    let new = Settings {
        view_mode: ViewMode::EditorOnly,
        ..old.clone()
    };
    assert_eq!(Effects::between(&old, &new), Effects::default());
}

#[test]
fn window_change_needs_no_effects() {
    let old = Settings::default();
    let new = Settings {
        window: WindowSettings {
            width: 640,
            height: 480,
            maximized: true,
            fullscreened: true,
        },
        ..old.clone()
    };
    assert_eq!(Effects::between(&old, &new), Effects::default());
}

#[test]
fn color_scheme_change_updates_scheme_and_reloads_shell_only() {
    let old = Settings::default();
    let new = Settings {
        color_scheme: ColorScheme::Dark,
        ..old.clone()
    };
    assert_eq!(
        Effects::between(&old, &new),
        Effects {
            color_scheme: true,
            editor_css: false,
            reload_shell: true,
        }
    );
}

// helper for asserting the effects of a settings change
fn assert_effects(change: impl FnOnce(&mut Settings), expected: Effects) {
    let old = Settings::default();
    let mut new = old.clone();
    change(&mut new);
    assert_eq!(Effects::between(&old, &new), expected);
}

#[test]
fn editor_background_change_regenerates_editor_css_only() {
    assert_effects(
        |s| s.editor_background = PaneBackground::on("#123456"),
        Effects {
            editor_css: true,
            ..Effects::default()
        },
    );
}

#[test]
fn preview_background_change_reloads_shell_only() {
    assert_effects(
        |s| s.preview_background = PaneBackground::on("#123456"),
        Effects {
            reload_shell: true,
            ..Effects::default()
        },
    );
}

#[test]
fn clearing_a_background_counts_as_a_change() {
    let old = Settings {
        editor_background: PaneBackground::on("#123456"),
        preview_background: PaneBackground::on("#654321"),
        ..Settings::default()
    };
    let new = Settings::default();
    assert_eq!(
        Effects::between(&old, &new),
        Effects {
            color_scheme: false,
            editor_css: true,
            reload_shell: true,
        }
    );
}

#[test]
fn everything_changing_triggers_every_effect() {
    let old = Settings::default();
    let new = Settings {
        color_scheme: ColorScheme::Light,
        editor_background: PaneBackground::on("#111111"),
        preview_background: PaneBackground::on("#222222"),
        ..old.clone()
    };
    assert_eq!(
        Effects::between(&old, &new),
        Effects {
            color_scheme: true,
            editor_css: true,
            reload_shell: true,
        }
    );
}

// ---------------------------------------------------------------------
// editor_css_text
// ---------------------------------------------------------------------

#[test]
fn editor_css_without_background_uses_scheme_palette() {
    let light = editor_css_text(None, false);
    assert!(
        light.contains("background-color: #ffffff; color: #241f31;"),
        "got: {light}"
    );

    let dark = editor_css_text(None, true);
    assert!(
        dark.contains("background-color: #242424; color: #ffffff;"),
        "got: {dark}"
    );
}

#[test]
fn editor_css_custom_light_background_gets_dark_text() {
    let css = editor_css_text(Some("#f0f0f0"), false);
    assert!(
        css.contains("background-color: #f0f0f0; color: #241f31;"),
        "got: {css}"
    );
}

#[test]
fn editor_css_custom_dark_background_gets_light_text() {
    let css = editor_css_text(Some("#101010"), false);
    assert!(
        css.contains("background-color: #101010; color: #ffffff;"),
        "got: {css}"
    );
}

#[test]
fn editor_css_custom_background_ignores_the_system_style() {
    for bg in ["#f0f0f0", "#101010", "rgb(10,20,30)"] {
        assert_eq!(
            editor_css_text(Some(bg), true),
            editor_css_text(Some(bg), false),
            "{bg}"
        );
    }
}

#[test]
fn editor_css_invalid_background_falls_back_to_palette() {
    for bad in ["", "not-a-color", "#12"] {
        assert_eq!(
            editor_css_text(Some(bad), true),
            editor_css_text(None, true),
            "{bad:?}"
        );
    }
}

#[test]
fn editor_css_rejects_injection_via_background() {
    let css = editor_css_text(Some("red; } body { display: none"), false);
    assert!(!css.contains("display: none"), "got: {css}");
}

#[test]
fn editor_css_targets_the_editor_and_is_well_formed() {
    let css = editor_css_text(None, false);
    assert!(
        css.starts_with("textview.silk-editor, textview.silk-editor text {"),
        "got: {css}"
    );
    assert_eq!(css.matches('{').count(), 1, "got: {css}");
    assert_eq!(css.matches('}').count(), 1, "got: {css}");
    assert!(css.trim_end().ends_with('}'), "got: {css}");
}

// ---------------------------------------------------------------------
// Selection colors
// ---------------------------------------------------------------------

// helper for generating a gray color
fn gray(level: f32) -> gdk::RGBA {
    gdk::RGBA::new(level, level, level, 1.0)
}

// helper for testing gutter scheme XML generation
fn for_gutter_scheme_case(mut check: impl FnMut(&str, &gdk::RGBA, &gdk::RGBA)) {
    for (background, foreground, dark) in
        [(gray(1.0), gray(0.0), false), (gray(0.1), gray(1.0), true)]
    {
        let xml = gutter_scheme_xml(&background, &foreground, dark);
        check(&xml, &background, &foreground);
    }
}

#[test]
fn mix_color_interpolates_between_its_endpoints() {
    let (black, white) = (gray(0.0), gray(1.0));

    assert_eq!(mix_color(&black, &white, 0.0), black);
    assert_eq!(mix_color(&black, &white, 1.0), white);
    assert_eq!(color_to_hex(&mix_color(&black, &white, 0.5)), "#808080");
}

#[test]
fn gutter_scheme_defines_selection_styles_that_differ_from_the_background() {
    for_gutter_scheme_case(|xml, background, foreground| {
        let selection = color_to_hex(&mix_color(background, foreground, SELECTION_MIX));

        assert!(xml.contains(r#"name="selection""#));
        assert!(xml.contains(r#"name="selection-unfocused""#));
        assert!(xml.contains(r#"name="search-match""#));
        assert!(xml.contains(&selection));
        assert_ne!(selection, color_to_hex(background));
    });
}

// ---------------------------------------------------------------------
// Formatting toolbar colors
// ---------------------------------------------------------------------

fn resolved_bar_palette(background: Option<&str>, dark: bool) -> BarCssPalette {
    BarCssPalette::resolve(background, dark).expect("valid editor palette")
}

#[test]
fn format_bar_css_uses_the_gutter_shade_of_a_custom_background() {
    let background = parse_color("#808080").expect("valid test color");
    let (shade, _, border) = chrome_shades(&background, false);
    let palette = resolved_bar_palette(Some("#808080"), false);
    let css = format_bar_css_text(&palette);

    assert!(css.contains(".silk-format-bar {"), "got: {css}");
    assert!(css.contains(&color_to_hex(&shade)), "got: {css}");
    assert!(css.contains(&color_to_hex(&border)), "got: {css}");
    assert_ne!(color_to_hex(&shade), color_to_hex(&background));
}

#[test]
fn format_bar_css_follows_the_scheme_palette_without_a_custom_background() {
    let light = format_bar_css_text(&resolved_bar_palette(None, false));
    let dark = format_bar_css_text(&resolved_bar_palette(None, true));

    assert!(light.contains(".silk-format-bar"));
    assert!(dark.contains(".silk-format-bar"));
    assert_ne!(light, dark);
}

#[test]
fn format_bar_css_has_balanced_braces() {
    let palette = resolved_bar_palette(Some("#123456"), true);
    let css = format_bar_css_text(&palette);

    assert_eq!(
        css.matches('{').count(),
        css.matches('}').count(),
        "got: {css}"
    );
    assert_eq!(css.matches('{').count(), 5, "got: {css}");
}

#[test]
fn formatting_and_find_bars_share_the_resolved_palette() {
    let palette = resolved_bar_palette(Some("#808080"), false);
    let format_css = format_bar_css_text(&palette);
    let find_css = find_bar_css_text(&palette);

    assert!(format_css.contains(&palette.background));
    assert!(format_css.contains(&palette.border));
    assert!(find_css.contains(&palette.background));
    assert!(find_css.contains(&palette.current));
    assert!(find_css.contains(&palette.border));
}

#[test]
fn find_bar_css_is_well_formed_and_follows_the_scheme_palette() {
    let light = find_bar_css_text(&resolved_bar_palette(None, false));
    let dark = find_bar_css_text(&resolved_bar_palette(None, true));

    assert!(light.starts_with(".silk-find-bar {"), "got: {light}");
    assert_ne!(light, dark);
    assert_eq!(
        light.matches('{').count(),
        light.matches('}').count(),
        "got: {light}"
    );
}

#[test]
fn css_rgba_converts_channels_to_bytes() {
    assert_eq!(
        color_to_css_rgba(&gdk::RGBA::new(1.0, 0.0, 0.5, 1.0), 0.25),
        "rgba(255, 0, 128, 0.25)"
    );
}

// ---------------------------------------------------------------------
// custom font
// ---------------------------------------------------------------------

#[test]
fn font_change_updates_editor_and_preview() {
    let mut new = Settings::default();
    new.font.set_custom(true, "Monospace 11");

    assert_eq!(
        Effects::between(&Settings::default(), &new),
        Effects {
            color_scheme: false,
            editor_css: true,
            reload_shell: true,
        }
    );
}

#[test]
fn system_font_adds_no_editor_rule() {
    assert_eq!(font_css_text(None), "");
}

#[test]
fn custom_font_adds_an_editor_rule() {
    let font = fonts::parse_font("Serif 14").unwrap();
    let css = font_css_text(Some(&font));

    assert!(css.starts_with("textview.silk-editor { font-family: serif;"));
    assert!(css.ends_with("font-size: 14pt; }"));
}

#[test]
fn gutter_scheme_defines_cursor_color() {
    for_gutter_scheme_case(|xml, _, foreground| {
        let expected = format!(
            "name=\"cursor\"\n        foreground=\"{}\"",
            color_to_hex(foreground),
        );

        assert!(xml.contains(&expected), "got: {xml}");
    });
}
