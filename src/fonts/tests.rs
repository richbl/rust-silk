//! Tests for the font preference and CSS generation (no display needed)

use super::*;

fn css(name: &str) -> String {
    css_declarations(&parse_font(name).unwrap())
}

#[test]
fn default_uses_system_font() {
    assert_eq!(FontPreference::default().active_font(), None);
}

#[test]
fn enabling_picks_the_default_font() {
    let mut font = FontPreference::default();
    font.set_custom(true, DEFAULT_CUSTOM_FONT);
    assert_eq!(font.name.as_deref(), Some(DEFAULT_CUSTOM_FONT));
    assert!(font.active_font().is_some());
}

#[test]
fn disabling_remembers_the_font() {
    let mut font = FontPreference {
        custom: true,
        name: Some("Serif 14".to_owned()),
    };
    font.set_custom(false, DEFAULT_CUSTOM_FONT);
    assert_eq!(font.active_font(), None);
    font.set_custom(true, DEFAULT_CUSTOM_FONT);
    assert_eq!(font.name.as_deref(), Some("Serif 14"));
}

#[test]
fn blank_font_is_rejected() {
    assert_eq!(parse_font(""), None);
    assert_eq!(parse_font("12"), None);
}

#[test]
fn css_quotes_named_families() {
    assert_eq!(
        css("Example Mono Bold Italic 12"),
        "font-family: \"Example Mono\"; font-style: italic; font-weight: 700; font-size: 12pt;"
    );
}

#[test]
fn css_keeps_generic_families_bare() {
    assert!(css("Monospace 11").starts_with("font-family: monospace;"));
    assert!(css("Sans 11").starts_with("font-family: sans-serif;"));
}

#[test]
fn css_handles_fractional_and_missing_sizes() {
    assert!(css("Serif 10.5").ends_with("font-size: 10.5pt;"));
    assert!(!css("Serif").contains("font-size"));
}

#[test]
fn css_escapes_quotes() {
    assert_eq!(css_family("A\"B"), "\"A\\\"B\"");
}

#[test]
fn css_family_cannot_close_a_style_element() {
    assert!(!css_family("</style>").contains('<'));
}

#[test]
fn missing_font_falls_back_to_the_system_look() {
    let installed = ["Example Mono".to_owned()];

    assert_eq!(
        available_font(parse_font("No Such Font 13"), &installed),
        None
    );
    assert!(available_font(parse_font("Example Mono 13"), &installed).is_some());
    assert!(available_font(parse_font("Monospace 11"), &[]).is_some());
}

#[test]
fn css_carries_the_font_width() {
    assert!(css("Serif Condensed 12").contains("font-stretch: condensed;"));
    assert!(!css("Serif 12").contains("font-stretch"));
}

#[test]
fn only_uninstalled_fonts_are_reported_missing() {
    let installed = ["Example Mono".to_owned()];

    assert_eq!(missing_font(Some("Gone 13"), &installed), Some("Gone 13"));
    assert_eq!(missing_font(Some("Example Mono 13"), &installed), None);
    assert_eq!(missing_font(None, &installed), None);
}
