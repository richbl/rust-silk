//! Printing the rendered Markdown document through `WebKit`

use crate::constants::UNTITLED_DOCUMENT;
use relm4::adw;
use relm4::gtk::gio;
use relm4::gtk::glib;
use relm4::prelude::*;
use sourceview5::prelude::FileExt;
use std::path::Path;
use webkit6::{PrintOperation, PrintOperationResponse};

use super::{App, Msg};

// The suggested PDF file name when printing to file (document's name with a `.pdf` extension)
fn pdf_file_name(basename: Option<&Path>) -> String {
    let stem = basename.map_or_else(
        || UNTITLED_DOCUMENT.to_owned(),
        |p| {
            let name = p.to_string_lossy().into_owned();
            name.strip_suffix(".md")
                .or_else(|| name.strip_suffix(".markdown"))
                .map_or_else(|| name.clone(), str::to_owned)
        },
    );
    format!("{stem}.pdf")
}

// The default page margins for printing, in millimeters
const MARGIN_MM: f64 = 20.0;

impl App {
    /// Show the native print dialog for the currently rendered document
    pub(super) fn print(&mut self, sender: &ComponentSender<Self>) {
        // Keep the operation alive until WebKit reports that printing has finished, and avoid
        // starting overlapping print jobs from the same window
        if self.print_operation.is_some() {
            return;
        }

        let operation = PrintOperation::new(&self.web_view);

        // Establish default page margins
        let page_setup = gtk::PageSetup::new();
        page_setup.set_top_margin(MARGIN_MM, gtk::Unit::Mm);
        page_setup.set_bottom_margin(MARGIN_MM, gtk::Unit::Mm);
        page_setup.set_left_margin(MARGIN_MM, gtk::Unit::Mm);
        page_setup.set_right_margin(MARGIN_MM, gtk::Unit::Mm);

        operation.set_page_setup(&page_setup);

        if let Some(uri) = self.suggested_pdf_uri() {
            let settings = gtk::PrintSettings::new();
            settings.set("output-uri", Some(&uri));
            settings.set("output-file-format", Some("pdf"));
            operation.set_print_settings(&settings);
        }

        let sender_finished = sender.clone();
        operation.connect_finished(move |_| {
            sender_finished.input(Msg::PrintFinished);
        });

        let sender_failed = sender.clone();
        operation.connect_failed(move |_, error| {
            sender_failed.input(Msg::PrintFailed(error.message().to_string()));
        });

        if matches!(
            operation.run_dialog(Some(&self.window)),
            PrintOperationResponse::Print
        ) {
            self.print_operation = Some(operation);
        }
    }

    // The suggested "Print to File" destination: the document as a PDF next to its source file,
    // or in the user's Documents folder when the document has no file yet
    fn suggested_pdf_uri(&self) -> Option<String> {
        let dir = self
            .file
            .as_ref()
            .and_then(gio::File::parent)
            .filter(|dir| dir.has_uri_scheme("file"))
            .or_else(|| {
                glib::user_special_dir(glib::UserDirectory::Documents).map(gio::File::for_path)
            })?;
        Some(dir.child(self.pdf_name()).uri().into())
    }

    // Returns the suggested PDF file name when printing to file
    fn pdf_name(&self) -> String {
        let basename = self
            .file
            .as_ref()
            .and_then(webkit6::prelude::FileExt::basename);
        pdf_file_name(basename.as_deref())
    }

    /// Release the completed print operation and report printing failures
    pub(super) fn update_print(&mut self, msg: Msg) {
        match msg {
            Msg::PrintFinished => self.print_operation = None,
            Msg::PrintFailed(error) => {
                self.print_operation = None;
                self.toasts.add_toast(adw::Toast::new(&format!(
                    "Could not print document: {error}"
                )));
            }
            _ => unreachable!("print handler called with unexpected message"),
        }
    }
}
