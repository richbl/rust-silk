//! Preferences dialog (`adw::PreferencesDialog`, libadwaita ≥ 1.5)
//!
//! The dialog keeps its own copy of `Settings`
//!
//! User edits are emitted to the parent as `Output`;
//! changes made elsewhere (the header-bar View popover) arrive as `PrefsMsg::Sync`. Signal
//! handlers are connected *after* the initial widget state is set so construction never emits
//! spurious changes

use relm4::adw;
use relm4::adw::prelude::*;
use relm4::gtk::{self, gdk};
use relm4::prelude::*;

use crate::fonts;
use crate::settings::{
    ColorScheme, INDENT_WIDTH_LABELS, Settings, ViewMode, default_custom_color,
    indent_width_from_index, indent_width_index, parse_color, sanitize_indent_width,
};

macro_rules! connect_preferences_handlers {
    ($widgets:expr, $sender:expr) => {{
        let s = $sender.clone();
        $widgets.layout_row.connect_selected_notify(move |row| {
            s.input(PrefsMsg::ViewMode(ViewMode::from_index(row.selected())));
        });
        let s = $sender.clone();
        $widgets.scheme_row.connect_selected_notify(move |row| {
            s.input(PrefsMsg::Scheme(ColorScheme::from_index(row.selected())));
        });
        let s = $sender.clone();
        $widgets.editor_row.connect_active_notify(move |row| {
            s.input(PrefsMsg::EditorCustom(row.is_active()));
        });
        let s = $sender.clone();
        $widgets.editor_color.connect_rgba_notify(move |button| {
            s.input(PrefsMsg::EditorColor(button.rgba()));
        });
        let s = $sender.clone();
        $widgets.preview_row.connect_active_notify(move |row| {
            s.input(PrefsMsg::PreviewCustom(row.is_active()));
        });
        let s = $sender.clone();
        $widgets
            .font_row
            .connect_enable_expansion_notify(move |row| {
                s.input(PrefsMsg::FontCustom(row.enables_expansion()));
            });
        let s = $sender.clone();
        $widgets.sync_row.connect_active_notify(move |row| {
            s.input(PrefsMsg::SyncScroll(row.is_active()));
        });
        let s = $sender.clone();
        $widgets
            .line_numbering_row
            .connect_active_notify(move |row| {
                s.input(PrefsMsg::LineNumbering(row.is_active()));
            });
        let s = $sender.clone();
        $widgets
            .format_toolbar_row
            .connect_active_notify(move |row| {
                s.input(PrefsMsg::FormatToolbar(row.is_active()));
            });
        let s = $sender.clone();
        $widgets
            .indent_spaces_row
            .connect_active_notify(move |row| {
                s.input(PrefsMsg::IndentSpaces(row.is_active()));
            });
        let s = $sender.clone();
        $widgets
            .indent_width_row
            .connect_selected_notify(move |row| {
                s.input(PrefsMsg::IndentWidth(indent_width_from_index(
                    row.selected(),
                )));
            });
        let s = $sender.clone();
        $widgets.spell_check_row.connect_active_notify(move |row| {
            s.input(PrefsMsg::SpellCheck(row.is_active()));
        });
        let s = $sender.clone();
        $widgets
            .remote_images_row
            .connect_active_notify(move |row| {
                s.input(PrefsMsg::RemoteImages(row.is_active()));
            });
        let s = $sender.clone();
        $widgets.preview_color.connect_rgba_notify(move |button| {
            s.input(PrefsMsg::PreviewColor(button.rgba()));
        });
    }};
}

pub struct Preferences {
    settings: Settings,
}

#[derive(Debug)]
pub enum PrefsMsg {
    /// Replace local state with the application's current state
    Sync(Settings),
    SyncScroll(bool),
    LineNumbering(bool),
    FormatToolbar(bool),
    IndentSpaces(bool),
    IndentWidth(u32),
    SpellCheck(bool),
    RemoteImages(bool),
    ViewMode(ViewMode),
    Scheme(ColorScheme),
    EditorCustom(bool),
    EditorColor(gdk::RGBA),
    PreviewCustom(bool),
    PreviewColor(gdk::RGBA),
    FontCustom(bool),
    FontName(String),
}

// Color parsing in custom settings
fn color_or_default(css: Option<&str>, default: &str) -> gdk::RGBA {
    css.and_then(parse_color)
        .or_else(|| parse_color(default))
        .unwrap_or(gdk::RGBA::WHITE)
}

// Add the font picker row inside the "Custom Font" expander
fn add_font_picker(
    expander: &adw::ExpanderRow,
    current: Option<&str>,
    sender: &ComponentSender<Preferences>,
) {
    // Show the system font in place of one that is not installed
    let installed = fonts::installed_families(&expander.pango_context());
    let missing = fonts::missing_font(current, &installed);
    let shown = if missing.is_some() { None } else { current };

    let s = sender.clone();
    let button = fonts::font_button(shown, move |name| s.input(PrefsMsg::FontName(name)));
    let row = adw::ActionRow::builder()
        .title("Font")
        .use_markup(false)
        .activatable_widget(&button)
        .build();

    // Name the missing font until another one is picked
    if let Some(name) = missing {
        row.set_subtitle(&format!("{name} is not installed"));
        let weak_row = row.downgrade();
        button.connect_font_desc_notify(move |_| {
            if let Some(row) = weak_row.upgrade() {
                row.set_subtitle("");
            }
        });
    }

    row.add_suffix(&button);
    expander.add_row(&row);
}

// The decision table of the dialog: current state + message in, next state out
fn apply(current: &Settings, msg: PrefsMsg, default_color: &str) -> Settings {
    let mut next = current.clone();

    match msg {
        PrefsMsg::Sync(settings) => return settings,
        PrefsMsg::SyncScroll(on) => next.sync_scroll = on,
        PrefsMsg::LineNumbering(on) => next.line_numbers = on,
        PrefsMsg::FormatToolbar(on) => next.format_toolbar = on,
        PrefsMsg::IndentSpaces(on) => next.indent_spaces = on,
        PrefsMsg::IndentWidth(width) => next.indent_width = sanitize_indent_width(width),
        PrefsMsg::SpellCheck(on) => next.spell_check = on,
        PrefsMsg::RemoteImages(on) => next.remote_images = on,
        PrefsMsg::FontCustom(on) => next.font.set_custom(on, &fonts::system_monospace_font()),
        PrefsMsg::FontName(name) => next.font.set_name(name),
        PrefsMsg::ViewMode(mode) => next.view_mode = mode,
        PrefsMsg::Scheme(scheme) => next.color_scheme = scheme,
        PrefsMsg::EditorCustom(on) => next.editor_background.set_enabled(on, default_color),
        PrefsMsg::PreviewCustom(on) => next.preview_background.set_enabled(on, default_color),
        PrefsMsg::EditorColor(rgba) => next.editor_background.set_color(rgba.to_str().to_string()),
        PrefsMsg::PreviewColor(rgba) => {
            next.preview_background.set_color(rgba.to_str().to_string());
        }
    }

    next
}

#[relm4::component(pub)]
impl SimpleComponent for Preferences {
    type Init = Settings;
    type Input = PrefsMsg;
    type Output = Settings;

    view! {
        adw::PreferencesDialog {
            set_title: "Preferences",

            add = &adw::PreferencesPage {

                add = &adw::PreferencesGroup {
                    set_title: "Layout",

                    #[name = "layout_row"]
                    add = &adw::ComboRow {
                        set_title: "Visible Panes",
                        set_model: Some(&gtk::StringList::new(&ViewMode::LABELS)),
                        #[watch]
                        set_selected: model.settings.view_mode.index(),
                    },

                    #[name = "sync_row"]
                    add = &adw::SwitchRow {
                        set_title: "Synchronized Scrolling",
                        set_subtitle: "Scroll the editor and preview together",
                        #[watch]
                        set_active: model.settings.sync_scroll,
                    },
                },

                add = &adw::PreferencesGroup {
                    set_title: "Appearance",
                    set_description: Some("Silk follows the light, dark, and system (default) styles. Custom backgrounds override each pane, and text color adjusts automatically."),

                    #[name = "scheme_row"]
                    add = &adw::ComboRow {
                        set_title: "Color Scheme",
                        set_model: Some(&gtk::StringList::new(&ColorScheme::LABELS)),
                        #[watch]
                        set_selected: model.settings.color_scheme.index(),
                    },

                    #[name = "editor_row"]
                    add = &adw::SwitchRow {
                        set_title: "Editor Background",
                        #[watch]
                        set_active: model.settings.editor_background.enabled,

                        #[name = "editor_color"]
                        add_suffix = &gtk::ColorDialogButton {
                            set_valign: gtk::Align::Center,
                            set_dialog: &gtk::ColorDialog::builder()
                                .title("Editor Background")
                                .with_alpha(false)
                                .build(),
                            #[watch]
                            set_sensitive: model.settings.editor_background.enabled,
                            #[watch]
                            set_rgba: &color_or_default(
                                model.settings.editor_background.color.as_deref(),
                                &default_custom_color(),
                            ),
                        },
                    },
                    #[name = "preview_row"]
                    add = &adw::SwitchRow {
                        set_title: "Preview Background",
                        #[watch]
                        set_active: model.settings.preview_background.enabled,

                        #[name = "preview_color"]
                        add_suffix = &gtk::ColorDialogButton {
                            set_valign: gtk::Align::Center,
                            set_dialog: &gtk::ColorDialog::builder()
                                .title("Preview Background")
                                .with_alpha(false)
                                .build(),
                            #[watch]
                            set_sensitive: model.settings.preview_background.enabled,
                            #[watch]
                            set_rgba: &color_or_default(
                                model.settings.preview_background.color.as_deref(),
                                &default_custom_color(),
                            ),
                        },
                    },

                    #[name = "font_row"]
                    add = &adw::ExpanderRow {
                        set_title: "Custom Font",
                        set_show_enable_switch: true,
                        #[watch]
                        set_enable_expansion: model.settings.font.custom,
                    },
                },

                add = &adw::PreferencesGroup {
                    set_title: "Editor",

                    #[name = "line_numbering_row"]
                    add = &adw::SwitchRow {
                        set_title: "Display Line Numbers",
                        #[watch]
                        set_active: model.settings.line_numbers,
                    },

                    #[name = "format_toolbar_row"]
                    add = &adw::SwitchRow {
                        set_title: "Show Formatting Toolbar",
                        #[watch]
                        set_active: model.settings.format_toolbar,
                    },

                    #[name = "spell_check_row"]
                    add = &adw::SwitchRow {
                        set_title: "Check Spelling",
                        #[watch]
                        set_active: model.settings.spell_check,
                    },

                    #[name = "indent_spaces_row"]
                    add = &adw::SwitchRow {
                        set_title: "Insert Spaces Instead of Tabs",
                        #[watch]
                        set_active: model.settings.indent_spaces,
                    },

                    #[name = "indent_width_row"]
                    add = &adw::ComboRow {
                        set_title: "Indent Width",
                        set_model: Some(&gtk::StringList::new(&INDENT_WIDTH_LABELS)),
                        #[watch]
                        set_selected: indent_width_index(model.settings.indent_width),
                    },
                },

                add = &adw::PreferencesGroup {
                    set_title: "Preview",

                    #[name = "remote_images_row"]
                    add = &adw::SwitchRow {
                        set_title: "Display Remote Images",
                        #[watch]
                        set_active: model.settings.remote_images,
                    },
                },                
            },
        }
    }

    fn init(
        settings: Settings,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = Preferences { settings };
        let widgets = view_output!();

        add_font_picker(
            &widgets.font_row,
            model.settings.font.name.as_deref(),
            &sender,
        );

        // Connect handlers after the initial state has been set
        connect_preferences_handlers!(widgets, sender);

        ComponentParts { model, widgets }
    }

    // Update the preferences struct implementation and update handler
    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>) {
        // `Sync` mirrors the application's state
        let is_sync = matches!(msg, PrefsMsg::Sync(_));
        let next = apply(&self.settings, msg, &default_custom_color());

        if next == self.settings {
            return;
        }

        if is_sync {
            self.settings = next;
        } else {
            self.settings = next.clone();
            let _ = sender.output(next);
        }
    }
}

#[cfg(test)]
mod tests;
