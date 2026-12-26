//! Appearance: settings changes, editor CSS and color scheme

use super::{App, Msg};
use crate::fonts;
use crate::preferences::PrefsMsg;
use crate::settings::{
    Settings, default_custom_color, parse_color, readable_foreground, scheme_palette,
};
use relm4::adw;
use relm4::gtk::{self, gdk, pango};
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
        let font = old.font.active_font() != new.font.active_font();
        Self {
            color_scheme,
            editor_css: font
                || old.editor_background.active_color() != new.editor_background.active_color(),
            reload_shell: font
                || color_scheme
                || old.remote_images != new.remote_images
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

// The editor font rule, or nothing so that the system monospace font applies
fn font_css_text(font: Option<&pango::FontDescription>) -> String {
    font.map_or_else(String::new, |font| {
        format!(
            "textview.silk-editor {{ {} }}",
            fonts::css_declarations(font)
        )
    })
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

// The chrome shades used by various UI elements for an editor background:
// (background, current-line background, border)
fn chrome_shades(editor_background: &gdk::RGBA, dark: bool) -> (gdk::RGBA, gdk::RGBA, gdk::RGBA) {
    let background = adjust_color(editor_background, if dark { 0.06 } else { -0.04 });
    let current = adjust_color(&background, if dark { 0.12 } else { -0.10 });
    let border = adjust_color(&background, if dark { 0.20 } else { -0.16 });

    (background, current, border)
}

// The resolved CSS colors shared by the formatting and find bars
struct BarCssPalette {
    background: String,
    current: String,
    border: String,
    foreground: String,
    hover: String,
    active: String,
    separator: String,
}

impl BarCssPalette {
    fn resolve(background: Option<&str>, dark: bool) -> Option<Self> {
        let (editor_background, _) = editor_palette(background, dark);
        let editor_background = parse_color(&editor_background)?;
        let (bar, current, border) = chrome_shades(&editor_background, dark);
        let foreground = parse_color(readable_foreground(&bar)).unwrap_or(gdk::RGBA::BLACK);

        Some(Self {
            background: color_to_hex(&bar),
            current: color_to_hex(&current),
            border: color_to_hex(&border),
            foreground: color_to_hex(&foreground),
            hover: color_to_css_rgba(&foreground, 0.10),
            active: color_to_css_rgba(&foreground, 0.18),
            separator: color_to_css_rgba(&foreground, 0.20),
        })
    }
}

// The formatting toolbar style-sheet: the gutter's shade of the editor background, with a top
// border, a readable foreground, and flat buttons whose hover/active fills follow that foreground
fn format_bar_css_text(palette: &BarCssPalette) -> String {
    format!(
        ".silk-format-bar {{ background-color: {}; border-top: 1px solid {}; }}\n\
         .silk-format-bar button {{ color: {}; }}\n\
         .silk-format-bar button:hover {{ background-color: {}; }}\n\
         .silk-format-bar button:active {{ background-color: {}; }}\n\
         .silk-format-bar separator {{ background-color: {}; }}",
        palette.background,
        palette.border,
        palette.foreground,
        palette.hover,
        palette.active,
        palette.separator,
    )
}

// The find bar style-sheet: the shade of the find bar background, with a bottom border,
// a readable foreground, and flat buttons whose hover/active fills follow that foreground
fn find_bar_css_text(palette: &BarCssPalette) -> String {
    format!(
        ".silk-find-bar {{ background-color: {}; border-bottom: 1px solid {}; }}\n\
         .silk-find-bar, .silk-find-bar button {{ color: {}; }}\n\
         .silk-find-bar entry {{ background-color: {}; }}\n\
         .silk-find-bar button:hover {{ background-color: {}; }}\n\
         .silk-find-bar button:active {{ background-color: {}; }}\n\
         .silk-find-bar-options > arrow, .silk-find-bar-options > contents \
             {{ background-color: {}; border: 1px solid {}; }}\n\
         .silk-find-bar-options, .silk-find-bar-options checkbutton {{ color: {}; }}\n\
         .silk-find-bar-options checkbutton check \
             {{ background-color: {}; border-color: {}; color: {}; }}\n\
         .silk-find-bar-options checkbutton:hover check {{ background-color: {}; }}\n\
         .silk-find-bar-options checkbutton:active check {{ background-color: {}; }}\n\
         .silk-find-bar-options checkbutton:checked check \
             {{ background-color: {}; color: {}; }}",
        palette.background,
        palette.border,
        palette.foreground,
        palette.current,
        palette.hover,
        palette.active,
        palette.background,
        palette.border,
        palette.foreground,
        palette.background,
        palette.border,
        palette.foreground,
        palette.hover,
        palette.active,
        palette.foreground,
        palette.background,
    )
}

// How far the selection color moves from the editor background toward the text color
const SELECTION_MIX: f32 = 0.35;
const SELECTION_UNFOCUSED_MIX: f32 = 0.20;

// How far a find-bar match moves from the editor background toward the highlight color
const SEARCH_MATCH_MIX: f32 = 0.45;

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

// Resolve the foreground and background colors for find-bar matches: a yellow highlight tinted
// by the editor background, so it reads as a highlight on light and dark backgrounds alike
fn search_match_palette(editor_background: &gdk::RGBA) -> (String, String) {
    let highlight = gdk::RGBA::new(1.0, 0.82, 0.0, 1.0);
    let background = mix_color(editor_background, &highlight, SEARCH_MATCH_MIX);

    (readable_hex(&background), color_to_hex(&background))
}

// The GTKSourceView style scheme for the gutter and formatting toolbar
struct GutterSchemePalette {
    editor_background: String,
    editor_foreground: String,
    gutter_background: String,
    gutter_foreground: String,
    current_background: String,
    current_foreground: String,
    border: String,
    selection_foreground: String,
    selection_background: String,
    selection_unfocused_foreground: String,
    selection_unfocused_background: String,
    search_match_foreground: String,
    search_match_background: String,
}

impl GutterSchemePalette {
    fn resolve(editor_background: &gdk::RGBA, editor_foreground: &gdk::RGBA, dark: bool) -> Self {
        let (gutter_background, current_background, border) =
            chrome_shades(editor_background, dark);
        let (
            selection_foreground,
            selection_background,
            selection_unfocused_foreground,
            selection_unfocused_background,
        ) = selection_palette(editor_background, editor_foreground);
        let (search_match_foreground, search_match_background) =
            search_match_palette(editor_background);

        Self {
            editor_background: color_to_hex(editor_background),
            editor_foreground: color_to_hex(editor_foreground),
            gutter_background: color_to_hex(&gutter_background),
            gutter_foreground: readable_hex(&gutter_background),
            current_background: color_to_hex(&current_background),
            current_foreground: readable_hex(&current_background),
            border: color_to_hex(&border),
            selection_foreground,
            selection_background,
            selection_unfocused_foreground,
            selection_unfocused_background,
            search_match_foreground,
            search_match_background,
        }
    }
}

// Generate the GTKSourceView style scheme XML
fn gutter_scheme_xml(
    editor_background: &gdk::RGBA,
    editor_foreground: &gdk::RGBA,
    dark: bool,
) -> String {
    let palette = GutterSchemePalette::resolve(editor_background, editor_foreground, dark);
    format_gutter_scheme_xml(&palette)
}

// Generate the GTKSourceView style scheme XML from a resolved palette
fn format_gutter_scheme_xml(palette: &GutterSchemePalette) -> String {
    format!(
        "{}{}{}",
        format_gutter_header(palette),
        format_gutter_selection(palette),
        format_gutter_layout(palette),
    )
}

// Generate the XML header and the editor text style
fn format_gutter_header(palette: &GutterSchemePalette) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<style-scheme
    id="silk-gutter"
    name="Silk Gutter"
    version="1.0"
    parent-scheme="classic">

    <style
        name="text"
        foreground="{}"
        background="{}"/>

    <style
        name="cursor"
        foreground="{}"/>"#,
        palette.editor_foreground, palette.editor_background, palette.editor_foreground,
    )
}

// Generate the XML for the selection and search-match styles
fn format_gutter_selection(palette: &GutterSchemePalette) -> String {
    format!(
        r#"

    <style
        name="selection"
        foreground="{}"
        background="{}"/>

    <style
        name="selection-unfocused"
        foreground="{}"
        background="{}"/>

    <style
        name="search-match"
        foreground="{}"
        background="{}"/>"#,
        palette.selection_foreground,
        palette.selection_background,
        palette.selection_unfocused_foreground,
        palette.selection_unfocused_background,
        palette.search_match_foreground,
        palette.search_match_background,
    )
}

// Generate the XML for the gutter and current-line styles, plus the formatting toolbar
fn format_gutter_layout(palette: &GutterSchemePalette) -> String {
    format!(
        r#"

    <style
        name="line-numbers"
        foreground="{}"
        background="{}"/>

    <style
        name="current-line-number"
        foreground="{}"
        background="{}"
        bold="true"/>

    <style
        name="line-numbers-border"
        background="{}"/>

</style-scheme>"#,
        palette.gutter_foreground,
        palette.gutter_background,
        palette.current_foreground,
        palette.current_background,
        palette.border,
    )
}

impl App {
    // Apply the editor CSS: custom background if set, otherwise the resolved scheme palette
    pub(super) fn apply_editor_css(&self) {
        let dark = adw::StyleManager::default().is_dark();
        let background = self.settings.editor_background.active_color();
        let bar_css =
            BarCssPalette::resolve(background, dark).map_or_else(String::new, |palette| {
                format!(
                    "{}\n{}",
                    format_bar_css_text(&palette),
                    find_bar_css_text(&palette),
                )
            });
        let css = format!(
            "{}\n{}\n{bar_css}",
            editor_css_text(background, dark),
            font_css_text(
                fonts::renderable_font(&self.settings.font, &self.window.pango_context()).as_ref()
            ),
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

        // A no-op when the change came from the editor's context menu
        self.spelling.set_enabled(self.settings.spell_check);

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

    // Handle the settings-related messages (view mode, color scheme, spelling, preferences dialog)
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
            Msg::SetSpellCheck(on) => {
                let mut next = self.settings.clone();
                next.spell_check = on;
                self.apply_settings(next, false);
            }
            Msg::SetSpellLanguage(language) => {
                let mut next = self.settings.clone();
                next.spell_language = language;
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
mod tests;
