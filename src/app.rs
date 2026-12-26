//! Main GUI window: editor, preview, file handling and view options

mod actions;
mod appearance;
mod component;
mod document;
mod file;
mod format;
mod preview;
mod print;
mod scroll;
mod search;
mod spelling;
mod view_menu;
mod window;

use format::FormatKind;
use relm4::adw;
use relm4::gtk::{self, gio};
use relm4::prelude::*;
use scroll::ScrollSync;
use search::SearchCommand;
use std::cell::RefCell;
use std::rc::Rc;
use webkit6::WebView;

use crate::preferences::Preferences;
use crate::settings::{ColorScheme, Settings, ViewMode};
use view_menu::ViewControls;

/// Actions that discard the current document (must first respect unsaved changes)
#[derive(Debug, Clone, Copy)]
pub enum Action {
    New,
    Open,
    Close,
}

/// Actions that can be performed without asking about unsaved changes
#[derive(Debug)]
pub enum Msg {
    BufferChanged,
    PreviewLoaded,
    /// Run `Action`, asking first about unsaved changes
    Request(Action),
    /// Run `Action` unconditionally. Just do it...
    Perform(Action),
    Save(Option<Action>),
    SaveAs(Option<Action>),
    SaveTo(gio::File, Option<Action>),
    Saved(gio::File, Option<Action>),
    SaveFailed(String),
    Loaded(gio::File, String),
    SetViewMode(ViewMode),
    SetColorScheme(ColorScheme),
    SettingsChanged(Settings),
    SetEditorBackground(bool),
    SetPreviewBackground(bool),
    SetSpellCheck(bool),
    SetSpellLanguage(Option<String>),
    EditorScrolled(f64),
    PreviewScrolled(f64),
    StyleChanged,
    ShowPreferences,
    ShowAbout,
    Toast(String),
    Print,
    PrintFinished,
    PrintFailed(String),
    Format(FormatKind),
    Search(SearchCommand),
    InsertImage,
    ImageChosen(gio::File),
}

/// The main window of the application
pub struct App {
    window: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    buffer: sourceview5::Buffer,
    gutter_style_manager: sourceview5::StyleSchemeManager,
    gutter_style_dir: std::path::PathBuf,
    web_view: WebView,
    print_operation: Option<webkit6::PrintOperation>,
    editor_view: sourceview5::View,
    editor_css: gtk::CssProvider,
    editor_vert_adj: gtk::Adjustment,
    sync: ScrollSync,
    preferences: Controller<Preferences>,
    search: search::Search,
    spelling: libspelling::TextBufferAdapter,
    controls: ViewControls,
    settings: Settings,
    file: Option<gio::File>,
    dirty: bool,
    preview_ready: bool,
    preview_base: Rc<RefCell<String>>,
}
