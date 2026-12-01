//! Appearance: settings changes, editor CSS and color scheme

use super::{App, Msg};
use crate::preferences::PrefsMsg;
use crate::settings::{
    Settings, default_custom_color, parse_color, readable_foreground, scheme_palette,
};
use relm4::adw;
use relm4::gtk::{self, gdk};
use relm4::prelude::*;
use sourceview5::prelude::*;
use std::fs;

// Which side effects a settings change requires
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Effects {
    /// Push the color scheme to libadwaita
    color_scheme: bool,
    /// Regenerate the editor style-sheet
    editor_css: bool,
    /// Reload the preview shell page
    reload_shell: bool,
}

impl Effects {
    fn between(old: &Settings, new: &Settings) -> Self {
        let color_scheme = old.color_scheme != new.color_scheme;
        Self {
            color_scheme,
            editor_css: old.editor_background.active_color()
                != new.editor_background.active_color(),
            reload_shell: color_scheme
                || old.preview_background.active_color() != new.preview_background.active_color(),
        }
    }
}

// Resolve the editor foreground and background colors
fn editor_palette(background: Option<&str>, dark: bool) -> (String, String) {
    if let Some((bg, rgba)) = background.and_then(|c| parse_color(c).map(|rgba| (c, rgba))) {
        (bg.to_owned(), readable_foreground(&rgba).to_string())
    } else {
        let (bg, fg) = scheme_palette(dark);
        (bg.to_owned(), fg.to_owned())
    }
}

// The editor style-sheet: a custom background wins (with a readable foreground), otherwise set
// the palette for the resolved light/dark style
fn editor_css_text(background: Option<&str>, dark: bool) -> String {
    let (bg, fg) = editor_palette(background, dark);

    format!(
        "textview.silk-editor, textview.silk-editor text \
         {{ background-color: {bg}; color: {fg}; }}"
    )
}

// Shift an RGBA color toward white or black
fn adjust_color(color: &gdk::RGBA, amount: f32) -> gdk::RGBA {
    let target = if amount >= 0.0 { 1.0 } else { 0.0 };
    let factor = amount.abs();

    gdk::RGBA::new(
        color.red() * (1.0 - factor) + target * factor,
        color.green() * (1.0 - factor) + target * factor,
        color.blue() * (1.0 - factor) + target * factor,
        1.0,
    )
}

// Blend a color `from` toward `to` (0.0 = `from`, 1.0 = `to`)
fn mix_color(from: &gdk::RGBA, to: &gdk::RGBA, amount: f32) -> gdk::RGBA {
    let mix = |a: f32, b: f32| a * (1.0 - amount) + b * amount;

    gdk::RGBA::new(
        mix(from.red(), to.red()),
        mix(from.green(), to.green()),
        mix(from.blue(), to.blue()),
        1.0,
    )
}

// Convert a 0.0..=1.0 color channel to a byte
fn channel_byte(channel: f32) -> u8 {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    byte
}

// Convert an RGBA color to an XML-compatible hexadecimal color
fn color_to_hex(color: &gdk::RGBA) -> String {
    let [r, g, b] = [color.red(), color.green(), color.blue()].map(channel_byte);

    format!("#{r:02X}{g:02X}{b:02X}")
}

// Convert an RGBA color to a CSS `rgba()` value with the given opacity
fn color_to_css_rgba(color: &gdk::RGBA, opacity: f32) -> String {
    let [r, g, b] = [color.red(), color.green(), color.blue()].map(channel_byte);

    format!("rgba({r}, {g}, {b}, {opacity})")
}

// Resolve a readable foreground as a hexadecimal color
fn readable_hex(background: &gdk::RGBA) -> String {
    let foreground = readable_foreground(background);

    parse_color(foreground).map_or_else(|| "#000000".to_owned(), |color| color_to_hex(&color))
}

// The gutter's and formatting toolbar's shades for an editor background:
// (background, current-line background, border)
fn gutter_shades(editor_background: &gdk::RGBA, dark: bool) -> (gdk::RGBA, gdk::RGBA, gdk::RGBA) {
    let background = adjust_color(editor_background, if dark { 0.06 } else { -0.04 });
    let current = adjust_color(&background, if dark { 0.12 } else { -0.10 });
    let border = adjust_color(&background, if dark { 0.20 } else { -0.16 });

    (background, current, border)
}

// The formatting toolbar style-sheet: the gutter's shade of the editor background, with a top
// border, a readable foreground, and flat buttons whose hover/active fills follow that foreground
fn format_bar_css_text(background: Option<&str>, dark: bool) -> String {
    let (editor_background, _) = editor_palette(background, dark);
    let Some(editor_background) = parse_color(&editor_background) else {
        return String::new();
    };

    let (bar, _, border) = gutter_shades(&editor_background, dark);
    let foreground = parse_color(readable_foreground(&bar)).unwrap_or(gdk::RGBA::BLACK);

    let bar = color_to_hex(&bar);
    let border = color_to_hex(&border);
    let color = color_to_hex(&foreground);
    let hover = color_to_css_rgba(&foreground, 0.10);
    let active = color_to_css_rgba(&foreground, 0.18);
    let separator = color_to_css_rgba(&foreground, 0.20);

    format!(
        ".silk-format-bar {{ background-color: {bar}; border-top: 1px solid {border}; }}\n\
         .silk-format-bar button {{ color: {color}; }}\n\
         .silk-format-bar button:hover {{ background-color: {hover}; }}\n\
         .silk-format-bar button:active {{ background-color: {active}; }}\n\
         .silk-format-bar separator {{ background-color: {separator}; }}"
    )
}

// How far the selection color moves from the editor background toward the text color
const SELECTION_MIX: f32 = 0.35;
const SELECTION_UNFOCUSED_MIX: f32 = 0.20;

// Resolve the foreground and background colors for focused and unfocused selections
fn selection_palette(
    editor_background: &gdk::RGBA,
    editor_foreground: &gdk::RGBA,
) -> (String, String, String, String) {
    let selection_background = mix_color(editor_background, editor_foreground, SELECTION_MIX);
    let selection_unfocused = mix_color(
        editor_background,
        editor_foreground,
        SELECTION_UNFOCUSED_MIX,
    );

    (
        readable_hex(&selection_background),
        color_to_hex(&selection_background),
        readable_hex(&selection_unfocused),
        color_to_hex(&selection_unfocused),
    )
}

// Generate the GTKSourceView style scheme XML
fn gutter_scheme_xml(
    editor_background: &gdk::RGBA,
    editor_foreground: &gdk::RGBA,
    dark: bool,
) -> String {
    let (gutter_background, current_background, border) = gutter_shades(editor_background, dark);
    let (
        selection_foreground,
        selection_background,
        selection_unfocused_foreground,
        selection_unfocused_background,
    ) = selection_palette(editor_background, editor_foreground);

    let editor_background = color_to_hex(editor_background);
    let editor_foreground = color_to_hex(editor_foreground);

    let gutter_background_hex = color_to_hex(&gutter_background);
    let gutter_foreground_hex = readable_hex(&gutter_background);

    let current_background_hex = color_to_hex(&current_background);
    let current_foreground_hex = readable_hex(&current_background);

    let border_hex = color_to_hex(&border);

    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<style-scheme
    id="silk-gutter"
    name="Silk Gutter"
    version="1.0"
    parent-scheme="classic">

    <style
        name="text"
        foreground="{editor_foreground}"
        background="{editor_background}"/>

    <style
        name="selection"
        foreground="{selection_foreground}"
        background="{selection_background}"/>

    <style
        name="selection-unfocused"
        foreground="{selection_unfocused_foreground}"
        background="{selection_unfocused_background}"/>

    <style
        name="line-numbers"
        foreground="{gutter_foreground_hex}"
        background="{gutter_background_hex}"/>

    <style
        name="current-line-number"
        foreground="{current_foreground_hex}"
        background="{current_background_hex}"
        bold="true"/>

    <style
        name="line-numbers-border"
        background="{border_hex}"/>

</style-scheme>"#
    )
}

impl App {
    // Apply the editor CSS: custom background if set, otherwise the resolved scheme palette
    pub(super) fn apply_editor_css(&self) {
        let dark = adw::StyleManager::default().is_dark();
        let background = self.settings.editor_background.active_color();
        let css = format!(
            "{}\n{}",
            editor_css_text(background, dark),
            format_bar_css_text(background, dark)
        );

        self.editor_css.load_from_string(&css);
        self.apply_gutter_style(dark);
    }

    // Handle settings change event or update window size/state depending on the application
    // context
    fn apply_settings(&mut self, new: Settings, from_prefs: bool) {
        if new == self.settings {
            return;
        }
        let old = std::mem::replace(&mut self.settings, new);

        if let Err(e) = self.settings.save() {
            eprintln!("Silk: could not save settings: {e}");
        }

        let effects = Effects::between(&old, &self.settings);
        if effects.color_scheme {
            adw::StyleManager::default().set_color_scheme(self.settings.color_scheme.to_adw());
        }
        if effects.editor_css {
            self.apply_editor_css();
        }
        if effects.reload_shell {
            self.reload_shell();
        }
        if !from_prefs {
            self.preferences.emit(PrefsMsg::Sync(self.settings.clone()));
        }
    }

    // Apply the dynamically generated GTKSourceView gutter style
    fn apply_gutter_style(&self, dark: bool) {
        let (editor_bg, editor_foreground) =
            editor_palette(self.settings.editor_background.active_color(), dark);

        let Some(editor_bg) = parse_color(&editor_bg) else {
            eprintln!("Silk: could not parse editor background for gutter styling");
            return;
        };

        let Some(editor_foreground) = parse_color(&editor_foreground) else {
            eprintln!("Silk: could not parse editor foreground for gutter styling");
            return;
        };

        let xml = gutter_scheme_xml(&editor_bg, &editor_foreground, dark);
        let path = self.gutter_style_dir.join("silk-gutter.xml");

        if let Err(e) = fs::write(&path, xml) {
            eprintln!("Silk: could not write GTKSourceView style scheme: {e}");
            return;
        }

        self.gutter_style_manager.force_rescan();

        let Some(scheme) = self.gutter_style_manager.scheme("silk-gutter") else {
            eprintln!("Silk: could not load GTKSourceView gutter style scheme");
            return;
        };

        self.buffer.set_style_scheme(Some(&scheme));
    }

    // Handle the settings-related messages (view mode, color scheme, preferences dialog)
    pub(super) fn update_settings(&mut self, msg: Msg) {
        match msg {
            Msg::SetViewMode(view_mode) => {
                let mut next = self.settings.clone();
                next.view_mode = view_mode;
                self.apply_settings(next, false);
            }
            Msg::SetColorScheme(color_scheme) => {
                let mut next = self.settings.clone();
                next.color_scheme = color_scheme;
                self.apply_settings(next, false);
            }
            Msg::SettingsChanged(settings) => {
                self.apply_settings(settings, true);
            }
            Msg::SetEditorBackground(on) => {
                let mut next = self.settings.clone();
                next.editor_background
                    .set_enabled(on, &default_custom_color());
                self.apply_settings(next, false);
            }
            Msg::SetPreviewBackground(on) => {
                let mut next = self.settings.clone();
                next.preview_background
                    .set_enabled(on, &default_custom_color());
                self.apply_settings(next, false);
            }
            _ => unreachable!("settings handler called with unexpected message"),
        }
    }
}

// Create the CSS provider for the editor styling and inject it into the default display
pub(super) fn build_editor_css() -> gtk::CssProvider {
    let editor_css = gtk::CssProvider::new();

    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &editor_css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    editor_css
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::PaneBackground;
    use crate::settings::{ColorScheme, ViewMode, WindowSettings};

    // ---------------------------------------------------------------------
    // Effects::between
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

    #[test]
    fn editor_background_change_regenerates_editor_css_only() {
        let old = Settings::default();
        let new = Settings {
            editor_background: PaneBackground::on("#123456"),
            ..old.clone()
        };
        assert_eq!(
            Effects::between(&old, &new),
            Effects {
                color_scheme: false,
                editor_css: true,
                reload_shell: false,
            }
        );
    }

    #[test]
    fn preview_background_change_reloads_shell_only() {
        let old = Settings::default();
        let new = Settings {
            preview_background: PaneBackground::on("#123456"),
            ..old.clone()
        };
        assert_eq!(
            Effects::between(&old, &new),
            Effects {
                color_scheme: false,
                editor_css: false,
                reload_shell: true,
            }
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

    fn gray(level: f32) -> gdk::RGBA {
        gdk::RGBA::new(level, level, level, 1.0)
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
        for (background, foreground, dark) in
            [(gray(1.0), gray(0.0), false), (gray(0.1), gray(1.0), true)]
        {
            let xml = gutter_scheme_xml(&background, &foreground, dark);
            let selection = color_to_hex(&mix_color(&background, &foreground, SELECTION_MIX));

            assert!(xml.contains(r#"name="selection""#));
            assert!(xml.contains(r#"name="selection-unfocused""#));
            assert!(xml.contains(&selection));
            assert_ne!(selection, color_to_hex(&background));
        }
    }

    // ---------------------------------------------------------------------
    // Formatting toolbar colors
    // ---------------------------------------------------------------------

    #[test]
    fn format_bar_css_uses_the_gutter_shade_of_a_custom_background() {
        let background = parse_color("#808080").expect("valid test color");
        let (shade, _, border) = gutter_shades(&background, false);
        let css = format_bar_css_text(Some("#808080"), false);

        assert!(css.contains(".silk-format-bar {"), "got: {css}");
        assert!(css.contains(&color_to_hex(&shade)), "got: {css}");
        assert!(css.contains(&color_to_hex(&border)), "got: {css}");
        assert_ne!(color_to_hex(&shade), color_to_hex(&background));
    }

    #[test]
    fn format_bar_css_follows_the_scheme_palette_without_a_custom_background() {
        let light = format_bar_css_text(None, false);
        let dark = format_bar_css_text(None, true);

        assert!(light.contains(".silk-format-bar"));
        assert!(dark.contains(".silk-format-bar"));
        assert_ne!(light, dark);
    }

    #[test]
    fn format_bar_css_has_balanced_braces() {
        let css = format_bar_css_text(Some("#123456"), true);

        assert_eq!(
            css.matches('{').count(),
            css.matches('}').count(),
            "got: {css}"
        );
        assert_eq!(css.matches('{').count(), 5, "got: {css}");
    }

    #[test]
    fn css_rgba_converts_channels_to_bytes() {
        assert_eq!(
            color_to_css_rgba(&gdk::RGBA::new(1.0, 0.0, 0.5, 1.0), 0.25),
            "rgba(255, 0, 128, 0.25)"
        );
    }
}
