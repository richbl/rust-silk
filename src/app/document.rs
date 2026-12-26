//! Document state, buffer setup, and document presentation helpers

use relm4::adw::prelude::*;
use relm4::gtk;
use relm4::prelude::*;
use std::path::Path;

use super::App;
use crate::constants::{ABOUT, APP_NAME, UNTITLED_DOCUMENT};

// The name to show for a document, given its file's base name (if any)
fn display_name(basename: Option<&Path>) -> String {
    basename.map_or_else(
        || UNTITLED_DOCUMENT.to_owned(),
        |p| p.to_string_lossy().into_owned(),
    )
}

// The window title: the name, prefixed with a bullet when there are unsaved changes
fn window_title(name: &str, dirty: bool) -> String {
    format!("{}{name}", if dirty { "• " } else { "" })
}

// `Save` is only meaningful when there are unsaved changes or no file yet, while `Save As` must
// stay available at all times (GNOME HIG)
fn save_enabled(dirty: bool, has_file: bool) -> bool {
    dirty || !has_file
}

// The Markdown shown in a fresh editor buffer
fn welcome_text() -> String {
    format!(
        "# Welcome to {APP_NAME}\n\n---\n\n### {ABOUT}\n\n**Start typing Markdown on the left, \
        and it gets rendered on the right**\n\n- Create, open, edit and save files\n\
        - Choose which windows to display in the application\n\
        - Toggle between light, dark and system themes\n\
        - Quickly format Markdown text with available formatting toolbar\n\
        - Search/Replace toolbar with search options\n\
        - Print your rendered Markdown document via the `Print...` menu\n\
        - In **Preferences**\n  \
        - Set synchronized window scrolling\n  \
        - Choose color schemes and customize background colors\n  \
        - Choose a custom font to display in the editor and preview windows\n  \
        - Show/hide line numbers in the editor\n  \
        - Show/hide the formatting toolbar in the editor\n  \
        - Enable multi-language spell checking in the editor\n  \
        - Set global tabbing/indenting behaviors\n  \
        - Toggle the display of remote images\n\n\
        ---\n"
    )
}

impl App {
    // Returns the file name for the window title
    pub(super) fn name(&self) -> String {
        let basename = self
            .file
            .as_ref()
            .and_then(webkit6::prelude::FileExt::basename);
        display_name(basename.as_deref())
    }

    // Returns the window title based on the file name and dirty state
    pub(super) fn title(&self) -> String {
        window_title(&self.name(), self.dirty)
    }

    pub(super) fn sync_save_action(&self) {
        self.window
            .action_set_enabled("win.save", save_enabled(self.dirty, self.file.is_some()));
    }

    // Returns the text content of the text buffer
    pub(super) fn text(&self) -> String {
        self.buffer
            .text(&self.buffer.start_iter(), &self.buffer.end_iter(), false)
            .to_string()
    }

    // Replace the buffer content without it being undo-able or counted as an edit
    pub(super) fn set_document_text(&mut self, text: &str) {
        self.buffer.begin_irreversible_action();
        self.buffer.set_text(text);
        self.buffer.end_irreversible_action();
        self.buffer.set_modified(false);
        self.dirty = false;
        self.push_preview();
    }
}

// Create the text buffer pre-filled with the welcome text, and notify the app when it changes
pub(super) fn build_buffer(sender: &ComponentSender<App>) -> sourceview5::Buffer {
    let welcome = welcome_text();

    let buffer = sourceview5::Buffer::new(None::<&gtk::TextTagTable>);
    buffer.set_text(&welcome);
    buffer.set_modified(false);

    let sender = sender.clone();
    buffer.connect_changed(move |_| sender.input(super::Msg::BufferChanged));

    buffer
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::markdown_to_html;

    #[test]
    fn display_name_without_a_file_is_untitled() {
        assert_eq!(display_name(None), UNTITLED_DOCUMENT);
    }

    #[test]
    fn display_name_uses_the_base_name() {
        assert_eq!(display_name(Some(Path::new("notes.md"))), "notes.md");
    }

    #[test]
    fn display_name_keeps_spaces_and_unicode() {
        assert_eq!(
            display_name(Some(Path::new("my notes – été.md"))),
            "my notes – été.md"
        );
    }

    #[cfg(unix)]
    #[test]
    fn display_name_is_lossy_for_non_utf8_names() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let path = Path::new(OsStr::from_bytes(b"bad\xff.md"));
        let name = display_name(Some(path));
        assert!(name.starts_with("bad"), "got: {name}");
        assert!(name.contains('\u{FFFD}'), "got: {name}");
        assert!(
            std::path::Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md")),
            "got: {name}"
        );
    }

    #[test]
    fn window_title_is_the_bare_name_when_clean() {
        assert_eq!(window_title("notes.md", false), "notes.md");
    }

    #[test]
    fn window_title_gets_a_bullet_when_dirty() {
        assert_eq!(window_title("notes.md", true), "• notes.md");
    }

    #[test]
    fn window_title_works_for_untitled_documents() {
        assert_eq!(window_title(UNTITLED_DOCUMENT, false), "Untitled Document");
        assert_eq!(window_title(UNTITLED_DOCUMENT, true), "• Untitled Document");
    }

    #[test]
    fn save_enabled_truth_table() {
        let cases = [
            (false, false, true),
            (true, false, true),
            (true, true, true),
            (false, true, false),
        ];
        for (dirty, has_file, expected) in cases {
            assert_eq!(
                save_enabled(dirty, has_file),
                expected,
                "dirty = {dirty}, has_file = {has_file}"
            );
        }
    }

    #[test]
    fn welcome_text_mentions_app_name_version_and_tagline() {
        let text = welcome_text();
        assert!(text.contains(APP_NAME), "got: {text}");
        assert!(text.contains(ABOUT), "got: {text}");
    }

    #[test]
    fn welcome_text_starts_with_a_title_and_ends_with_a_newline() {
        let text = welcome_text();
        assert!(
            text.starts_with(&format!("# Welcome to {APP_NAME}\n")),
            "got: {text}"
        );
        assert!(text.ends_with('\n'));
    }

    #[test]
    fn welcome_text_renders_as_expected_markdown() {
        let html = markdown_to_html(&welcome_text());

        assert!(
            html.contains(&format!("<h1>Welcome to {APP_NAME}</h1>")),
            "got: {html}"
        );
        assert!(html.contains(&format!("<h3>{ABOUT}</h3>")), "got: {html}");
        assert!(html.contains("<strong>Preferences</strong>"), "got: {html}");
        assert_eq!(html.matches("<li>").count(), 15, "got: {html}");
    }

    #[test]
    fn welcome_text_is_stable_across_calls() {
        assert_eq!(welcome_text(), welcome_text());
    }
}
