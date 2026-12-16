//! Application-window lifecycle and one-time widget setup

use relm4::adw;
use relm4::adw::prelude::*;
use relm4::gtk::{self, glib};
use relm4::prelude::*;

use super::actions::register_window_actions;
use super::{App, Msg};
use crate::constants::{ABOUT, APP_ID, APP_NAME};
use crate::settings::{Settings, WindowSettings};

/// Issue tracker used by the "Report an issue" row
const ISSUE_URL: &str = "https://github.com/richbl/rust-silk/issues/new?template=issue-report.md";

impl App {
    // Shows the about dialog for the application
    fn show_about(&self) {
        adw::AboutDialog::builder()
            .application_name(APP_NAME)
            .application_icon(APP_ID)
            .version(env!("CARGO_PKG_VERSION"))
            .comments(ABOUT)
            .copyright("Copyright ©2026 Rich Bloch")
            .issue_url(ISSUE_URL)
            .developers(vec!["Rich Bloch".to_owned()])
            .website("https://github.com/richbl/rust-silk")
            .license_type(gtk::License::MitX11)
            .build()
            .present(Some(&self.window));
    }

    // Updates UI state or general messages depending on the component
    pub(super) fn update_ui(&mut self, msg: Msg) {
        match msg {
            Msg::ShowPreferences => self.preferences.widget().present(Some(&self.window)),
            Msg::ShowAbout => self.show_about(),
            Msg::Toast(message) => self.toasts.add_toast(adw::Toast::new(&message)),
            _ => unreachable!("UI handler called with unexpected message"),
        }
    }

    pub(super) fn sync_initial_state(
        &self,
        root: &adw::ApplicationWindow,
        buffer: &sourceview5::Buffer,
        sender: &ComponentSender<Self>,
    ) {
        connect_close_request(root, buffer, sender);
        register_window_actions(root, sender);
        self.sync_save_action();
        self.sync_format_actions();
        self.sync_search_actions();
    }
}

// Add standard application icons to the GTK icon theme
pub(super) fn register_app_icons() {
    if let Some(display) = gtk::gdk::Display::default() {
        let path = format!("/{}/icons", APP_ID.replace('.', "/"));
        gtk::IconTheme::for_display(&display).add_resource_path(&path);
    }
}

/// Clip a bar's content horizontally instead of letting it set the pane's minimum width
pub(super) fn clip_horizontally(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    let clip = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .kinetic_scrolling(false)
        .hexpand(true)
        .child(child)
        .build();

    // Swallow wheel/touchpad scrolling so the content never moves
    let block_scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
    block_scroll.set_propagation_phase(gtk::PropagationPhase::Capture);
    block_scroll.connect_scroll(|_, _, _| gtk::glib::Propagation::Stop);
    clip.add_controller(block_scroll);

    clip
}

// Prompt before closing when the document has unsaved changes
fn connect_close_request(
    root: &adw::ApplicationWindow,
    buffer: &sourceview5::Buffer,
    sender: &ComponentSender<App>,
) {
    let sender = sender.clone();
    let buffer = buffer.clone();

    root.connect_close_request(move |window| {
        if buffer.is_modified() {
            sender.input(Msg::Request(super::Action::Close));
            return glib::Propagation::Stop;
        }

        let (width, height) = window.default_size();
        let mut settings = Settings::load();
        settings.window = WindowSettings {
            width,
            height,
            maximized: window.is_maximized(),
            fullscreened: window.is_fullscreen(),
        };

        if let Err(error) = settings.save() {
            eprintln!("Silk: could not save window state: {error}");
        }

        glib::Propagation::Proceed
    });
}

// Re-apply the editor styling whenever the system light/dark preference changes
pub(super) fn connect_style_changes(sender: &ComponentSender<App>) {
    let sender = sender.clone();
    adw::StyleManager::default().connect_dark_notify(move |_| sender.input(Msg::StyleChanged));
}

// Split the editor and preview 50/50 once the paned has a real width, then stop
pub(super) fn center_paned(paned: &gtk::Paned) {
    paned.add_tick_callback(|paned, _| {
        let width = paned.width();
        if width > 0 {
            paned.set_position(width / 2);
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
}

// Create gutter style based on the required cached XML styles file
pub(super) fn setup_gutter_style_manager() -> (sourceview5::StyleSchemeManager, std::path::PathBuf)
{
    let gutter_style_dir = glib::user_cache_dir().join(APP_ID).join("gtksourceview");

    if let Err(error) = std::fs::create_dir_all(&gutter_style_dir) {
        eprintln!("Silk: could not create GTKSourceView style directory: {error}");
    }

    let gutter_style_manager = sourceview5::StyleSchemeManager::default();

    if let Some(path) = gutter_style_dir.to_str() {
        gutter_style_manager.append_search_path(path);
    } else {
        eprintln!("Silk: invalid GTKSourceView style directory");
    }

    (gutter_style_manager, gutter_style_dir)
}
