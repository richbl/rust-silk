//! Formatting toolbar: Markdown formatting commands for the editor pane
//!
//! The text transformations are pure functions in `edit`; this module holds the toolbar widget
//! and the glue that applies an `Edit` to the text buffer

mod edit;

use relm4::gtk::{self, prelude::*};

use super::App;
pub use edit::FormatKind;
use edit::{Edit, apply};

impl FormatKind {
    // Toolbar layout: buttons in the same group are visually linked
    const GROUPS: &'static [&'static [Self]] = &[
        &[Self::Bold, Self::Italic],
        &[Self::Bullets, Self::Numbered],
        &[Self::Link],
    ];

    fn icon(self) -> &'static str {
        match self {
            Self::Bold => "format-text-bold-symbolic",
            Self::Italic => "format-text-italic-symbolic",
            Self::Bullets => "view-list-bullet-symbolic",
            Self::Numbered => "view-list-ordered-symbolic",
            Self::Link => "insert-link-symbolic",
        }
    }

    fn tooltip(self) -> &'static str {
        match self {
            Self::Bold => "Bold (Ctrl+B)",
            Self::Italic => "Italic (Ctrl+I)",
            Self::Bullets => "Bulleted List",
            Self::Numbered => "Numbered List",
            Self::Link => "Link (Ctrl+K)",
        }
    }

    // Must match the action names registered in `actions.rs`
    fn action_name(self) -> &'static str {
        match self {
            Self::Bold => "win.format-bold",
            Self::Italic => "win.format-italic",
            Self::Bullets => "win.format-bullets",
            Self::Numbered => "win.format-numbered",
            Self::Link => "win.format-link",
        }
    }
}

/// Build the formatting toolbar: icon buttons wired to `win.format-*` actions. Buttons never take
/// focus on click, so the editor keeps its selection and cursor
pub(super) fn build_format_toolbar() -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    bar.add_css_class("toolbar");
    // Colored to match the editor background (see `format_bar_css_text` in `appearance.rs`)
    bar.add_css_class("silk-format-bar");

    for (index, group) in FormatKind::GROUPS.iter().enumerate() {
        if index > 0 {
            bar.append(&gtk::Separator::new(gtk::Orientation::Vertical));
        }

        for kind in *group {
            let button = gtk::Button::builder()
                .icon_name(kind.icon())
                .tooltip_text(kind.tooltip())
                .action_name(kind.action_name())
                .focus_on_click(false)
                .build();
            button.add_css_class("flat");
            bar.append(&button);
        }
    }

    bar
}

impl App {
    /// Formatting only makes sense while the editor pane is visible
    pub(super) fn sync_format_actions(&self) {
        let enabled = self.settings.view_mode.shows_editor();

        for kind in FormatKind::ALL {
            self.window.action_set_enabled(kind.action_name(), enabled);
        }
    }

    /// Run a formatting command against the editor's current selection
    pub(super) fn update_format(&self, kind: FormatKind) {
        let edit = apply(kind, &self.text(), self.selection_offsets());
        self.apply_edit(&edit);
    }

    // Selection (or cursor) as character offsets
    fn selection_offsets(&self) -> (usize, usize) {
        let to_usize = |offset: i32| usize::try_from(offset).unwrap_or_default();

        if let Some((start, end)) = self.buffer.selection_bounds() {
            (to_usize(start.offset()), to_usize(end.offset()))
        } else {
            let cursor = to_usize(self.buffer.cursor_position());
            (cursor, cursor)
        }
    }

    fn iter_at(&self, offset: usize) -> gtk::TextIter {
        self.buffer
            .iter_at_offset(i32::try_from(offset).unwrap_or(i32::MAX))
    }

    // Apply an edit as a single undo step, then restore the selection it asks for
    fn apply_edit(&self, edit: &Edit) {
        self.buffer.begin_user_action();

        if edit.start != edit.end {
            let mut start = self.iter_at(edit.start);
            let mut end = self.iter_at(edit.end);
            self.buffer.delete(&mut start, &mut end);
        }

        if !edit.replacement.is_empty() {
            let mut at = self.iter_at(edit.start);
            self.buffer.insert(&mut at, &edit.replacement);
        }

        self.buffer.end_user_action();

        let (from, to) = edit.selection;
        self.buffer
            .select_range(&self.iter_at(to), &self.iter_at(from));
    }
}
