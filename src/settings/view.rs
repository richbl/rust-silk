//! View preferences: which panes are visible and which color scheme is used

use relm4::adw;
use serde::{Deserialize, Serialize};

fn choice_index<T: PartialEq>(choices: &[T], choice: &T) -> u32 {
    let Some(index) = choices.iter().position(|candidate| candidate == choice) else {
        return u32::default();
    };

    u32::try_from(index).unwrap_or_default()
}

fn choice_from_index<T: Copy + Default>(choices: &[T], index: u32) -> T {
    match usize::try_from(index) {
        Ok(index) => choices.get(index).copied().unwrap_or_default(),
        Err(_) => T::default(),
    }
}

/// User preferences view configuration structure
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ViewMode {
    EditorOnly,
    PreviewOnly,
    #[default]
    Both,
}

impl ViewMode {
    pub const ALL: [Self; 3] = [Self::EditorOnly, Self::PreviewOnly, Self::Both];
    pub const LABELS: [&'static str; 3] = ["Editor Only", "Preview Only", "Editor and Preview"];

    /// Get the index of the current view mode
    pub fn index(self) -> u32 {
        choice_index(&Self::ALL, &self)
    }

    /// Get `ViewMode` from index
    pub fn from_index(index: u32) -> Self {
        choice_from_index(&Self::ALL, index)
    }

    /// Are we in editor mode?
    pub fn shows_editor(self) -> bool {
        self != Self::PreviewOnly
    }

    /// Are we in preview mode?
    pub fn shows_preview(self) -> bool {
        self != Self::EditorOnly
    }
}

/// Color scheme preference configuration structure
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ColorScheme {
    #[default]
    System,
    Light,
    Dark,
}

impl ColorScheme {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
    pub const LABELS: [&'static str; 3] = ["Follow System", "Light", "Dark"];

    /// Get the index of the current color scheme
    pub fn index(self) -> u32 {
        choice_index(&Self::ALL, &self)
    }

    /// Get `ColorScheme` from index
    pub fn from_index(index: u32) -> Self {
        choice_from_index(&Self::ALL, index)
    }

    /// Set the color scheme
    pub fn to_adw(self) -> adw::ColorScheme {
        match self {
            Self::System => adw::ColorScheme::Default,
            Self::Light => adw::ColorScheme::ForceLight,
            Self::Dark => adw::ColorScheme::ForceDark,
        }
    }
}

/// Indent widths (in spaces) offered in **Preferences**
pub const INDENT_WIDTHS: [u32; 3] = [2, 4, 8];

/// Labels for `INDENT_WIDTHS`
pub const INDENT_WIDTH_LABELS: [&str; 3] = ["2 Spaces", "4 Spaces", "8 Spaces"];

/// The default indent width
pub const DEFAULT_INDENT_WIDTH: u32 = 4;

/// Replace an unsupported indent width (e.g. from a hand-edited config) with the default
pub fn sanitize_indent_width(width: u32) -> u32 {
    if INDENT_WIDTHS.contains(&width) {
        width
    } else {
        DEFAULT_INDENT_WIDTH
    }
}

/// Position of an indent width in `INDENT_WIDTHS`, for selecting it in a combo row
pub fn indent_width_index(width: u32) -> u32 {
    choice_index(&INDENT_WIDTHS, &sanitize_indent_width(width))
}

/// The indent width at a combo row position (the default if the position is out of range)
pub fn indent_width_from_index(index: u32) -> u32 {
    usize::try_from(index)
        .ok()
        .and_then(|index| INDENT_WIDTHS.get(index))
        .copied()
        .unwrap_or(DEFAULT_INDENT_WIDTH)
}

#[cfg(test)]
mod tests;
