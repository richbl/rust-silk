//! File handling: open, save, save-as and the unsaved-changes prompt

use relm4::adw;
use relm4::adw::prelude::*;
use relm4::gtk::{self, gio, glib};
use relm4::prelude::*;
use std::path::{Component, Path, PathBuf};

use super::{Action, App, Msg};

// Load a file and send the appropriate success or error message
pub(super) fn load_file(file: gio::File, sender: ComponentSender<App>) {
    glib::spawn_future_local(async move {
        match file.load_contents_future().await {
            Ok((bytes, _)) => match String::from_utf8(bytes.to_vec()) {
                Ok(text) => sender.input(Msg::Loaded(file, text)),
                Err(_) => sender.input(Msg::Toast("That file is not valid UTF-8 text".into())),
            },
            Err(e) => sender.input(Msg::Toast(format!("Could not open file: {}", e.message()))),
        }
    });
}

impl App {
    // Run an action that replaces or closes the current document
    pub(super) fn perform(&mut self, action: Action, sender: &ComponentSender<Self>) {
        match action {
            Action::New => {
                self.file = None;
                self.sync_preview_base();
                self.set_document_text("");
            }
            Action::Open => self.show_open_dialog(sender),
            Action::Close => {
                self.buffer.set_modified(false);
                self.window.close();
            }
        }
    }

    // Handle the file-related messages (save, save as, loaded, ...)
    pub(super) fn update_file(&mut self, msg: Msg, sender: &ComponentSender<Self>) {
        match msg {
            Msg::Save(then) => match self.file.clone() {
                Some(file) => self.write_file(file, then, sender),
                None => self.show_save_dialog(then, sender),
            },
            Msg::SaveAs(then) => self.show_save_dialog(then, sender),
            Msg::SaveTo(file, then) => self.write_file(file, then, sender),
            Msg::Saved(file, then) => {
                self.file = Some(file);
                self.sync_preview_base();
                if let Some(action) = then {
                    self.perform(action, sender);
                }
            }
            Msg::SaveFailed(error) => {
                self.buffer.set_modified(true);
                self.dirty = true;
                self.toasts
                    .add_toast(adw::Toast::new(&format!("Could not save file: {error}")));
            }
            Msg::Loaded(file, text) => {
                self.file = Some(file);
                self.sync_preview_base();
                self.set_document_text(&text);
            }
            _ => unreachable!("file message handler called with unexpected message"),
        }
    }

    // Confirm whether the user wants to discard unsaved changes before proceeding with an action
    pub(super) fn confirm_discard(&self, action: Action, sender: &ComponentSender<Self>) {
        let dialog = adw::AlertDialog::builder()
            .heading("Save Changes?")
            .body(format!(
                "“{}” has unsaved changes. If you don’t save, they will be lost.",
                self.name()
            ))
            .close_response("cancel")
            .default_response("save")
            .build();

        dialog.add_responses(&[
            ("cancel", "_Cancel"),
            ("discard", "_Discard"),
            ("save", "_Save"),
        ]);

        dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
        dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);

        let window = self.window.clone();
        let sender = sender.clone();
        glib::spawn_future_local(async move {
            match dialog.choose_future(Some(&window)).await.as_str() {
                "save" => sender.input(Msg::Save(Some(action))),
                "discard" => sender.input(Msg::Perform(action)),
                _ => {}
            }
        });
    }

    // Show the file open dialog and load the chosen file
    pub(super) fn show_open_dialog(&self, sender: &ComponentSender<Self>) {
        let dialog = markdown_dialog("Open Markdown File");
        let window = self.window.clone();
        let sender = sender.clone();

        glib::spawn_future_local(async move {
            let file = match dialog.open_future(Some(&window)).await {
                Ok(file) => file,
                Err(e) => {
                    report_dialog_error(&sender, &e, "Could not open file");
                    return;
                }
            };
            load_file(file, sender);
        });
    }

    // Show the image chooser (starting in the document's folder) and report the chosen image
    pub(super) fn show_image_dialog(&self, sender: &ComponentSender<Self>) {
        let dialog = image_dialog("Insert Image");
        if let Some(folder) = self.file.as_ref().and_then(gio::File::parent) {
            dialog.set_initial_folder(Some(&folder));
        }
        let window = self.window.clone();
        let sender = sender.clone();

        glib::spawn_future_local(async move {
            match dialog.open_future(Some(&window)).await {
                Ok(file) if is_portal_file(&file, &glib::user_runtime_dir()) => {
                    sender.input(Msg::Toast(PORTAL_IMAGE_MESSAGE.into()));
                }
                Ok(file) => sender.input(Msg::ImageChosen(file)),
                Err(e) => report_dialog_error(&sender, &e, "Could not choose image"),
            }
        });
    }

    // Show the file save dialog, optionally continuing with an action afterwards
    fn show_save_dialog(&self, then: Option<Action>, sender: &ComponentSender<Self>) {
        let dialog = markdown_dialog("Save Markdown File");
        match &self.file {
            Some(file) => dialog.set_initial_file(Some(file)),
            None => dialog.set_initial_name(Some("Untitled.md")),
        }
        let window = self.window.clone();
        let sender = sender.clone();

        glib::spawn_future_local(async move {
            match dialog.save_future(Some(&window)).await {
                Ok(file) => sender.input(Msg::SaveTo(file, then)),
                Err(e) => report_dialog_error(&sender, &e, "Could not save file"),
            }
        });
    }

    // Write the buffer content to a file asynchronously
    fn write_file(
        &mut self,
        file: gio::File,
        then: Option<Action>,
        sender: &ComponentSender<Self>,
    ) {
        let bytes = self.text().into_bytes();

        // Mark clean up front so edits made during the async write stay dirty
        self.buffer.set_modified(false);
        self.dirty = false;

        let sender = sender.clone();
        glib::spawn_future_local(async move {
            match file
                .replace_contents_future(bytes, None, false, gio::FileCreateFlags::NONE)
                .await
            {
                Ok(_) => sender.input(Msg::Saved(file, then)),
                Err((_, e)) => sender.input(Msg::SaveFailed(e.message().to_string())),
            }
        });
    }
}

const PORTAL_IMAGE_MESSAGE: &str =
    "Silk can’t link to that image: the sandbox can’t access its folder";

// Is `file` a temporary stand-in from the document portal? Its path must never be written into a
// document, because it means nothing outside the sandbox
fn is_portal_file(file: &gio::File, runtime_dir: &Path) -> bool {
    file.path()
        .is_some_and(|path| path.starts_with(runtime_dir.join("doc")))
}

// Create a file dialog filtered for Markdown files
fn markdown_dialog(title: &str) -> gtk::FileDialog {
    let markdown = gtk::FileFilter::new();
    markdown.set_name(Some("Markdown"));
    markdown.add_mime_type("text/markdown");
    markdown.add_suffix("md");
    markdown.add_suffix("markdown");

    filtered_dialog(title, &markdown)
}

// The image types the preview can display
const IMAGE_MIME_TYPES: [&str; 7] = [
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/webp",
    "image/svg+xml",
    "image/avif",
    "image/bmp",
];
const IMAGE_SUFFIXES: [&str; 8] = ["png", "jpg", "jpeg", "gif", "webp", "svg", "avif", "bmp"];

// Create a file dialog filtered for images
fn image_dialog(title: &str) -> gtk::FileDialog {
    let images = gtk::FileFilter::new();
    images.set_name(Some("Images"));
    for mime_type in IMAGE_MIME_TYPES {
        images.add_mime_type(mime_type);
    }
    for suffix in IMAGE_SUFFIXES {
        images.add_suffix(suffix);
    }

    filtered_dialog(title, &images)
}

// Create a file dialog that offers `primary` (selected by default) and "All Files"
fn filtered_dialog(title: &str, primary: &gtk::FileFilter) -> gtk::FileDialog {
    let all = gtk::FileFilter::new();
    all.set_name(Some("All Files"));
    all.add_pattern("*");

    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(primary);
    filters.append(&all);

    gtk::FileDialog::builder()
        .title(title)
        .filters(&filters)
        .default_filter(primary)
        .build()
}

/// How the document should refer to `image`: relative to the document's folder when the image is
/// nearby, otherwise by absolute path (which is also what an unsaved document gets)
pub(super) fn image_reference(document: Option<&gio::File>, image: &gio::File) -> String {
    let Some(target) = image.path() else {
        return image.uri().to_string();
    };

    let relative = document
        .and_then(gio::File::parent)
        .and_then(|folder| folder.path())
        .and_then(|folder| relative_path(&folder, &target));

    relative.unwrap_or(target).to_string_lossy().into_owned()
}

// How many folders up a relative path may climb before an absolute path reads better
const MAX_PARENT_STEPS: usize = 3;

// The path from folder `from` to `to` (both absolute), or `None` when they have little in common
// or the result would climb too far
fn relative_path(from: &Path, to: &Path) -> Option<PathBuf> {
    if !from.is_absolute() || !to.is_absolute() {
        return None;
    }

    let from: Vec<Component> = from.components().collect();
    let to: Vec<Component> = to.components().collect();

    // Sharing only the root isn't "nearby"
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let parents = from.len() - shared;
    if shared < 2 || parents > MAX_PARENT_STEPS {
        return None;
    }

    let mut path = PathBuf::new();
    for _ in 0..parents {
        path.push("..");
    }
    for component in &to[shared..] {
        path.push(component.as_os_str());
    }

    (!path.as_os_str().is_empty()).then_some(path)
}

// The toast text for a failed dialog operation, or `None` when the user simply dismissed
// or cancelled the dialog
fn dialog_error_message(error: &glib::Error, context: &str) -> Option<String> {
    if error.matches(gtk::DialogError::Dismissed) || error.matches(gtk::DialogError::Cancelled) {
        None
    } else {
        Some(format!("{context}: {}", error.message()))
    }
}

// Handle errors from asynchronous file dialogs or other operations
fn report_dialog_error(sender: &ComponentSender<App>, error: &glib::Error, context: &str) {
    if let Some(message) = dialog_error_message(error, context) {
        sender.input(Msg::Toast(message));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_path_to_a_file_in_the_same_folder() {
        assert_eq!(
            relative_path(Path::new("/home/u/docs"), Path::new("/home/u/docs/a.png")),
            Some(PathBuf::from("a.png"))
        );
    }

    #[test]
    fn relative_path_into_a_subfolder() {
        assert_eq!(
            relative_path(
                Path::new("/home/u/docs"),
                Path::new("/home/u/docs/img/a.png")
            ),
            Some(PathBuf::from("img/a.png"))
        );
    }

    #[test]
    fn relative_path_climbs_to_a_nearby_folder() {
        assert_eq!(
            relative_path(Path::new("/home/u/docs"), Path::new("/home/u/pics/a.png")),
            Some(PathBuf::from("../pics/a.png"))
        );
        assert_eq!(
            relative_path(Path::new("/home/u/docs/x"), Path::new("/home/u/a.png")),
            Some(PathBuf::from("../../a.png"))
        );
    }

    #[test]
    fn relative_path_gives_up_when_the_paths_share_only_the_root_or_climb_too_far() {
        assert_eq!(
            relative_path(Path::new("/home/u/docs"), Path::new("/mnt/disk/a.png")),
            None
        );
        assert_eq!(
            relative_path(Path::new("/a/b/c/d/e"), Path::new("/a/x.png")),
            None
        );
    }

    #[test]
    fn relative_path_requires_absolute_paths_and_a_real_target() {
        assert_eq!(
            relative_path(Path::new("docs"), Path::new("/a/b.png")),
            None
        );
        assert_eq!(relative_path(Path::new("/a"), Path::new("b.png")), None);
        assert_eq!(relative_path(Path::new("/a/b"), Path::new("/a/b")), None);
    }

    #[test]
    fn images_are_referenced_relative_to_a_saved_document() {
        let document = gio::File::for_path("/home/u/docs/notes.md");
        let image = gio::File::for_path("/home/u/docs/img/a b.png");
        assert_eq!(image_reference(Some(&document), &image), "img/a b.png");
    }

    #[test]
    fn images_are_referenced_by_absolute_path_without_a_saved_document() {
        let image = gio::File::for_path("/home/u/pics/a.png");
        assert_eq!(image_reference(None, &image), "/home/u/pics/a.png");
    }

    #[test]
    fn images_far_from_the_document_are_referenced_by_absolute_path() {
        let document = gio::File::for_path("/home/u/docs/notes.md");
        let image = gio::File::for_path("/mnt/disk/a.png");
        assert_eq!(image_reference(Some(&document), &image), "/mnt/disk/a.png");
    }

    #[test]
    fn document_portal_files_are_recognized() {
        let runtime = Path::new("/run/user/1000");
        let portal = gio::File::for_path("/run/user/1000/doc/1a2b/a.png");
        let local = gio::File::for_path("/home/u/pics/a.png");
        assert!(is_portal_file(&portal, runtime));
        assert!(!is_portal_file(&local, runtime));
    }

    #[test]
    fn dismissed_dialog_is_not_reported() {
        let error = glib::Error::new(gtk::DialogError::Dismissed, "dismissed");
        assert_eq!(dialog_error_message(&error, "Could not open file"), None);
    }

    #[test]
    fn cancelled_dialog_is_not_reported() {
        let error = glib::Error::new(gtk::DialogError::Cancelled, "cancelled");
        assert_eq!(dialog_error_message(&error, "Could not open file"), None);
    }

    #[test]
    fn failed_dialog_is_reported_with_context() {
        let error = glib::Error::new(gtk::DialogError::Failed, "boom");
        assert_eq!(
            dialog_error_message(&error, "Could not open file").as_deref(),
            Some("Could not open file: boom")
        );
    }

    #[test]
    fn errors_from_other_domains_are_reported() {
        let error = glib::Error::new(glib::FileError::Noent, "no such file");
        assert_eq!(
            dialog_error_message(&error, "Could not save file").as_deref(),
            Some("Could not save file: no such file")
        );
    }
}
