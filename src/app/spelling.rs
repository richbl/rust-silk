//! Spell checking for the editor, provided by `libspelling`

use relm4::adw::prelude::*;
use relm4::gtk::{self, gdk, glib};
use relm4::prelude::*;
use sourceview5::prelude::*;

use super::{App, Msg};
use crate::settings::Settings;

/// The `GtkSourceView` language that marks code and URLs as `no-spell-check`
const LANGUAGE_ID: &str = "markdown";

// Tell `GtkSourceView` the buffer holds Markdown, so that code spans, code blocks and link targets
// are skipped by the spell checker. Syntax highlighting stays off to keep the editor's appearance
fn set_markdown_language(buffer: &sourceview5::Buffer) {
    buffer.set_highlight_syntax(false);

    if let Some(language) = sourceview5::LanguageManager::default().language(LANGUAGE_ID) {
        buffer.set_language(Some(&language));
    } else {
        eprintln!("Silk: Markdown language definition not found; code and URLs will be checked");
    }
}

// Refresh the suggestions before the context menu opens, for both pointer and keyboard
fn connect_context_menu(view: &sourceview5::View, adapter: &libspelling::TextBufferAdapter) {
    let click = gtk::GestureClick::new();
    click.set_button(gdk::BUTTON_SECONDARY);
    click.set_propagation_phase(gtk::PropagationPhase::Capture);

    let spelling = adapter.clone();
    click.connect_pressed(move |gesture, _, x, y| {
        let Some(view) = gesture.widget().and_downcast::<sourceview5::View>() else {
            return;
        };
        let buffer = view.buffer();

        // Move the cursor to the clicked word, unless that would discard a selection
        if !buffer.has_selection() {
            #[expect(clippy::cast_possible_truncation)]
            let (x, y) =
                view.window_to_buffer_coords(gtk::TextWindowType::Widget, x as i32, y as i32);

            if let Some(iter) = view.iter_at_location(x, y) {
                buffer.place_cursor(&iter);
            }
        }

        spelling.update_corrections();
    });
    view.add_controller(click);

    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);

    let spelling = adapter.clone();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        let shift_f10 = key == gdk::Key::F10 && modifiers.contains(gdk::ModifierType::SHIFT_MASK);
        if key == gdk::Key::Menu || shift_f10 {
            spelling.update_corrections();
        }
        glib::Propagation::Proceed
    });
    view.add_controller(keys);
}

// Report changes made from the context menu, so that they are saved with the settings
fn connect_menu_changes(adapter: &libspelling::TextBufferAdapter, sender: &ComponentSender<App>) {
    let s = sender.clone();
    adapter.connect_enabled_notify(move |adapter| {
        s.input(Msg::SetSpellCheck(adapter.is_enabled()));
    });

    let s = sender.clone();
    adapter.connect_language_notify(move |adapter| {
        s.input(Msg::SetSpellLanguage(adapter.language().map(Into::into)));
    });
}

/// Attach spell checking to the editor. The returned adapter must be kept alive
pub(super) fn build(
    sender: &ComponentSender<App>,
    buffer: &sourceview5::Buffer,
    view: &sourceview5::View,
    settings: &Settings,
) -> libspelling::TextBufferAdapter {
    libspelling::init();
    set_markdown_language(buffer);

    let checker = libspelling::Checker::default();
    let adapter = libspelling::TextBufferAdapter::new(buffer, &checker);

    // Without a saved choice, the checker follows the system locale
    if let Some(language) = settings.spell_language.as_deref() {
        adapter.set_language(language);
    }
    adapter.set_enabled(settings.spell_check);

    view.set_extra_menu(Some(&adapter.menu_model()));
    view.insert_action_group("spelling", Some(&adapter));
    connect_context_menu(view, &adapter);
    connect_menu_changes(&adapter, sender);

    adapter
}
