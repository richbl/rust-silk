//! Formatting toolbar: Markdown formatting commands for the editor pane
//!
//! The text transformations are pure functions in `edit`; this module holds the toolbar widget
//! and the glue that applies an `Edit` to the text buffer

mod edit;

use super::App;
pub use edit::FormatKind;

use edit::{Edit, IndentStyle, apply, continue_line, image_from_path};
use relm4::gtk::{self, gdk, gio, glib, prelude::*};

/// Register the custom bundled toolbar icons with the icon theme
pub(super) fn register_icons() {
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::IconTheme::for_display(&display).add_resource_path("/io/github/richbl/Silk/icons");
    }
}

/// The window action that asks for an image file to insert (see `App::show_image_dialog`)
const INSERT_IMAGE_ACTION: &str = "win.insert-image";

impl FormatKind {
    // Toolbar layout: buttons in the same group sit together, with a separator between groups
    const GROUPS: &'static [&'static [Self]] = &[
        &[Self::Bold, Self::Italic, Self::Strikethrough, Self::Code],
        &[Self::Heading, Self::Quote],
        &[Self::Bullets, Self::Numbered, Self::Tasks],
        &[Self::Indent, Self::Outdent],
        &[Self::Link, Self::Image],
    ];

    fn icon(self) -> &'static str {
        match self {
            Self::Bold => "silk-text-bold-symbolic",
            Self::Italic => "silk-text-italic-symbolic",
            Self::Strikethrough => "silk-text-strikethrough-symbolic",
            Self::Code => "silk-code-symbolic",
            Self::Heading => "silk-headings-symbolic",
            Self::Quote => "silk-quotation-symbolic",
            Self::Bullets => "silk-view-list-bullet-symbolic",
            Self::Numbered => "silk-view-list-ordered-symbolic",
            Self::Tasks => "silk-checkbox-symbolic",
            Self::Outdent => "silk-indent-less-symbolic",
            Self::Indent => "silk-indent-more-symbolic",
            Self::Link => "silk-insert-link-symbolic",
            Self::Image => "silk-insert-image-symbolic",
        }
    }

    fn tooltip(self) -> &'static str {
        match self {
            Self::Bold => "Bold (Ctrl+B)",
            Self::Italic => "Italic (Ctrl+I)",
            Self::Strikethrough => "Strikethrough (Ctrl+Shift+X)",
            Self::Code => "Code (Ctrl+E)",
            Self::Heading => "Heading (Cycles through levels 1–3)",
            Self::Quote => "Blockquote",
            Self::Bullets => "Unordered List",
            Self::Numbered => "Ordered List",
            Self::Tasks => "Task List",
            Self::Outdent => "Unindent (Ctrl+[)",
            Self::Indent => "Indent (Ctrl+])",
            Self::Link => "Link (Ctrl+K)",
            Self::Image => "Insert Image",
        }
    }

    // Must match the action names registered in `actions.rs`
    fn action_name(self) -> &'static str {
        match self {
            Self::Bold => "win.format-bold",
            Self::Italic => "win.format-italic",
            Self::Strikethrough => "win.format-strikethrough",
            Self::Code => "win.format-code",
            Self::Heading => "win.format-heading",
            Self::Quote => "win.format-quote",
            Self::Bullets => "win.format-bullets",
            Self::Numbered => "win.format-numbered",
            Self::Tasks => "win.format-tasks",
            Self::Outdent => "win.format-outdent",
            Self::Indent => "win.format-indent",
            Self::Link => "win.format-link",
            Self::Image => "win.format-image",
        }
    }
}

/// Build the formatting toolbar: icon buttons wired to `win.format-*` actions, with a separator
/// between groups. Buttons never take focus on click, so the editor keeps its selection and cursor
pub(super) fn build_format_toolbar() -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    bar.add_css_class("toolbar");
    // Colored to match the editor background (see `format_bar_css_text` in `appearance.rs`)
    bar.add_css_class("silk-format-bar");

    for (index, group) in FormatKind::GROUPS.iter().enumerate() {
        if index > 0 {
            bar.append(&gtk::Separator::new(gtk::Orientation::Vertical));
        }

        // Buttons sit closer together within a group than the groups do to each other
        let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 2);

        for kind in *group {
            if *kind == FormatKind::Image {
                buttons.append(&image_menu_button());
                continue;
            }

            let button = gtk::Button::builder()
                .icon_name(kind.icon())
                .tooltip_text(kind.tooltip())
                .action_name(kind.action_name())
                .focus_on_click(false)
                .build();
            button.add_css_class("flat");
            buttons.append(&button);
        }

        bar.append(&buttons);
    }

    bar
}

// The image button is a menu: choose an image file, or type in an address
fn image_menu_button() -> gtk::MenuButton {
    let menu = gio::Menu::new();
    menu.append(Some("Choose Image File…"), Some(INSERT_IMAGE_ACTION));
    menu.append(
        Some("Enter Image Address"),
        Some(FormatKind::Image.action_name()),
    );

    gtk::MenuButton::builder()
        .icon_name(FormatKind::Image.icon())
        .tooltip_text(FormatKind::Image.tooltip())
        .menu_model(&menu)
        .focus_on_click(false)
        .css_classes(["flat"])
        .build()
}

impl App {
    /// Formatting only makes sense while the editor pane is visible
    pub(super) fn sync_format_actions(&self) {
        let enabled = self.settings.view_mode.shows_editor();

        for kind in FormatKind::ALL {
            self.window.action_set_enabled(kind.action_name(), enabled);
        }
        self.window.action_set_enabled(INSERT_IMAGE_ACTION, enabled);
    }

    /// Insert an image chosen with the file chooser at the editor's selection
    pub(super) fn insert_image_file(&self, file: &gio::File) {
        let path = super::file::image_reference(self.file.as_ref(), file);
        let edit = image_from_path(&self.text(), selection_offsets(&self.buffer), &path);
        apply_edit(&self.buffer, &edit);
    }

    /// Run a formatting command against the editor's current selection
    pub(super) fn update_format(&self, kind: FormatKind) {
        let indent = IndentStyle {
            spaces: self.settings.indent_spaces,
            width: usize::try_from(self.settings.indent_width).unwrap_or(4),
        };
        let edit = apply(kind, &self.text(), selection_offsets(&self.buffer), indent);
        apply_edit(&self.buffer, &edit);
    }
}

/// Continue (or end) list items and block quotes when Enter is pressed in the editor. Shift+Enter,
/// or Enter with any other modifier, always inserts a plain newline
pub(super) fn connect_list_continuation(view: &sourceview5::View, buffer: &sourceview5::Buffer) {
    let buffer = buffer.clone();
    let controller = gtk::EventControllerKey::new();

    // Capture phase: this must run before the text view inserts its own newline
    controller.set_propagation_phase(gtk::PropagationPhase::Capture);
    controller.connect_key_pressed(move |controller, key, _, state| {
        let modifiers = gdk::ModifierType::SHIFT_MASK
            | gdk::ModifierType::CONTROL_MASK
            | gdk::ModifierType::ALT_MASK
            | gdk::ModifierType::SUPER_MASK;
        let is_enter = matches!(key, gdk::Key::Return | gdk::Key::KP_Enter);

        // A selection is replaced by Enter as usual
        if !is_enter || state.intersects(modifiers) || buffer.selection_bounds().is_some() {
            return glib::Propagation::Proceed;
        }

        let (cursor, _) = selection_offsets(&buffer);
        let text = buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), false)
            .to_string();

        let Some(edit) = continue_line(&text, cursor) else {
            return glib::Propagation::Proceed;
        };

        apply_edit(&buffer, &edit);

        // Keep the new line in view, as a normal Enter would
        if let Some(text_view) = controller
            .widget()
            .and_then(|widget| widget.downcast::<gtk::TextView>().ok())
        {
            let mut cursor = iter_at(&buffer, edit.selection.1);
            text_view.scroll_to_iter(&mut cursor, 0.0, false, 0.0, 0.0);
        }

        glib::Propagation::Stop
    });

    view.add_controller(controller);
}

// Selection (or cursor) as character offsets
fn selection_offsets(buffer: &sourceview5::Buffer) -> (usize, usize) {
    let to_usize = |offset: i32| usize::try_from(offset).unwrap_or_default();

    if let Some((start, end)) = buffer.selection_bounds() {
        (to_usize(start.offset()), to_usize(end.offset()))
    } else {
        let cursor = to_usize(buffer.cursor_position());
        (cursor, cursor)
    }
}

fn iter_at(buffer: &sourceview5::Buffer, offset: usize) -> gtk::TextIter {
    buffer.iter_at_offset(i32::try_from(offset).unwrap_or(i32::MAX))
}

// Apply an edit as a single undo step, then restore the selection it asks for
fn apply_edit(buffer: &sourceview5::Buffer, edit: &Edit) {
    buffer.begin_user_action();

    if edit.start != edit.end {
        let mut start = iter_at(buffer, edit.start);
        let mut end = iter_at(buffer, edit.end);
        buffer.delete(&mut start, &mut end);
    }

    if !edit.replacement.is_empty() {
        let mut at = iter_at(buffer, edit.start);
        buffer.insert(&mut at, &edit.replacement);
    }

    buffer.end_user_action();

    let (from, to) = edit.selection;
    buffer.select_range(&iter_at(buffer, to), &iter_at(buffer, from));
}
