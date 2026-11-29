use super::PaneBackground;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Wrap {
    bg: PaneBackground,
}

#[test]
fn legacy_string_migrates_to_enabled() {
    let w: Wrap = toml::from_str("bg = \"#123456\"").unwrap();
    assert_eq!(w.bg, PaneBackground::on("#123456"));
}

#[test]
fn disabled_color_survives_round_trip() {
    let bg = PaneBackground {
        enabled: false,
        color: Some("#abcdef".into()),
    };
    let text = toml::to_string(&Wrap { bg: bg.clone() }).unwrap();
    assert_eq!(toml::from_str::<Wrap>(&text).unwrap().bg, bg);
}

#[test]
fn toggling_off_and_on_restores_last_color() {
    let mut bg = PaneBackground::default();
    bg.set_enabled(true, "#000001");
    bg.set_color("#ff0000".into());
    bg.set_enabled(false, "#000001");
    assert_eq!(bg.active_color(), None);
    bg.set_enabled(true, "#000001");
    assert_eq!(bg.active_color(), Some("#ff0000"));
}
