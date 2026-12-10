//! Custom font handling: persistence, CSS generation and the font picker button
//!
//! Use the system font unless "Custom Font" is enabled

use relm4::gtk::prelude::*;
use relm4::gtk::{self, gio, glib::translate::IntoGlib, pango};
use serde::{Deserialize, Serialize};

/// Fallback when the desktop does not report a system monospace font
pub const DEFAULT_CUSTOM_FONT: &str = "Monospace 11";

/// The font choice: `name` survives toggling `custom` off
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FontPreference {
    pub custom: bool,
    /// A Pango font description, e.g. `Example Mono Bold 12`
    pub name: Option<String>,
}

impl FontPreference {
    /// The font to apply, or `None` to use the system font
    #[must_use]
    pub fn active_font(&self) -> Option<pango::FontDescription> {
        if !self.custom {
            return None;
        }

        self.name.as_deref().and_then(parse_font)
    }

    /// Switch the custom font on or off without discarding the remembered font
    pub fn set_custom(&mut self, on: bool, default: &str) {
        self.custom = on;
        if on && self.name.is_none() {
            self.name = Some(default.to_owned());
        }
    }

    /// Remember a new font; ignored while the custom font is off
    pub fn set_name(&mut self, name: String) {
        if self.custom {
            self.name = Some(name);
        }
    }
}

/// The desktop's monospace font, as the starting choice for a custom font
#[must_use]
pub fn system_monospace_font() -> String {
    const SCHEMA: &str = "org.gnome.desktop.interface";
    const KEY: &str = "monospace-font-name";

    // Reading a missing schema or key aborts the process, so look both up first
    gio::SettingsSchemaSource::default()
        .and_then(|source| source.lookup(SCHEMA, true))
        .filter(|schema| schema.has_key(KEY))
        .map(|_| gio::Settings::new(SCHEMA).string(KEY).to_string())
        .filter(|name| parse_font(name).is_some())
        .unwrap_or_else(|| DEFAULT_CUSTOM_FONT.to_owned())
}

// Keep a font only if at least one of its families can be rendered
fn available_font(
    font: Option<pango::FontDescription>,
    installed: &[String],
) -> Option<pango::FontDescription> {
    const GENERIC: [&str; 5] = ["monospace", "serif", "sans", "sans-serif", "system-ui"];
    let known = |family: &str| {
        GENERIC.iter().any(|g| g.eq_ignore_ascii_case(family))
            || installed.iter().any(|i| i.eq_ignore_ascii_case(family))
    };

    font.filter(|f| {
        f.family()
            .is_some_and(|list| list.split(',').any(|family| known(family.trim())))
    })
}

/// The names of the font families that can be rendered
#[must_use]
pub fn installed_families(context: &pango::Context) -> Vec<String> {
    context
        .list_families()
        .iter()
        .map(|family| family.name().to_string())
        .collect()
}

// Substitute the system font name in the picker
#[must_use]
pub fn missing_font<'a>(name: Option<&'a str>, installed: &[String]) -> Option<&'a str> {
    name.filter(|name| {
        let font = parse_font(name);
        font.is_some() && available_font(font, installed).is_none()
    })
}

/// The custom font to draw with, or `None` for the system look (switched off or not installed)
#[must_use]
pub fn renderable_font(
    preference: &FontPreference,
    context: &pango::Context,
) -> Option<pango::FontDescription> {
    available_font(preference.active_font(), &installed_families(context))
}

/// Parse a Pango font description, rejecting one without a family
#[must_use]
pub fn parse_font(name: &str) -> Option<pango::FontDescription> {
    let description = pango::FontDescription::from_string(name);
    let has_family = description.family().is_some_and(|f| !f.trim().is_empty());

    has_family.then_some(description)
}

// One CSS family name: generic aliases stay bare, everything else is quoted and escaped
fn css_family(family: &str) -> String {
    match family.to_ascii_lowercase().as_str() {
        "monospace" => "monospace".to_owned(),
        "serif" => "serif".to_owned(),
        "sans" | "sans-serif" => "sans-serif".to_owned(),
        _ => {
            let safe: String = family.chars().filter(|c| !c.is_control()).collect();
            let escaped = safe
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('<', "\\3C ");
            format!("\"{escaped}\"")
        }
    }
}

// The CSS size declaration, or nothing when the description carries no size
fn css_size(description: &pango::FontDescription) -> String {
    let size = description.size();
    if size <= 0 {
        return String::new();
    }

    let unit = if description.is_size_absolute() {
        "px"
    } else {
        "pt"
    };

    format!(
        " font-size: {}{unit};",
        f64::from(size) / f64::from(pango::SCALE)
    )
}

// The CSS family list for a description
fn css_families(description: &pango::FontDescription) -> String {
    description.family().map_or_else(String::new, |list| {
        list.split(',')
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(css_family)
            .collect::<Vec<_>>()
            .join(", ")
    })
}

// The CSS width declaration, or nothing for a normal width
fn css_stretch(description: &pango::FontDescription) -> &'static str {
    match description.stretch() {
        pango::Stretch::UltraCondensed => " font-stretch: ultra-condensed;",
        pango::Stretch::ExtraCondensed => " font-stretch: extra-condensed;",
        pango::Stretch::Condensed => " font-stretch: condensed;",
        pango::Stretch::SemiCondensed => " font-stretch: semi-condensed;",
        pango::Stretch::SemiExpanded => " font-stretch: semi-expanded;",
        pango::Stretch::Expanded => " font-stretch: expanded;",
        pango::Stretch::ExtraExpanded => " font-stretch: extra-expanded;",
        pango::Stretch::UltraExpanded => " font-stretch: ultra-expanded;",
        _ => "",
    }
}

/// CSS declarations for a font, as used by both the editor and the preview
#[must_use]
pub fn css_declarations(description: &pango::FontDescription) -> String {
    let style = match description.style() {
        pango::Style::Italic => "italic",
        pango::Style::Oblique => "oblique",
        _ => "normal",
    };

    format!(
        "font-family: {}; font-style: {style}; font-weight: {};{}{}",
        css_families(description),
        description.weight().into_glib(),
        css_stretch(description),
        css_size(description)
    )
}

/// A button showing the current font which opens the "Select Font" dialog
pub fn font_button(
    current: Option<&str>,
    on_change: impl Fn(String) + 'static,
) -> gtk::FontDialogButton {
    let dialog = gtk::FontDialog::builder()
        .title("Select Font")
        .modal(true)
        .build();
    let button = gtk::FontDialogButton::builder()
        .dialog(&dialog)
        .level(gtk::FontLevel::Font)
        .use_font(true)
        .use_size(false)
        .valign(gtk::Align::Center)
        .build();

    // Set the initial font before connecting, so it is not reported as a change
    let initial = current
        .and_then(parse_font)
        .unwrap_or_else(|| pango::FontDescription::from_string(&system_monospace_font()));
    button.set_font_desc(&initial);

    button.connect_font_desc_notify(move |button| {
        if let Some(description) = button.font_desc() {
            on_change(description.to_string());
        }
    });

    button
}

#[cfg(test)]
mod tests;
