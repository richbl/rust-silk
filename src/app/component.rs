//! Relm4 component declaration, widget tree, initialization, and message dispatch

use relm4::adw;
use relm4::adw::prelude::*;
use relm4::gtk::{self, gio};
use relm4::prelude::*;
use sourceview5::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use super::actions::{AboutAction, PreferencesAction, PrintAction, SaveAsAction};
use super::document::build_buffer;
use super::window::clip_horizontally;
use super::window::{
    center_paned, connect_style_changes, register_app_icons, setup_gutter_style_manager,
};
use super::{App, Msg, appearance, format, preview, scroll, search, spelling, view_menu};
use crate::preferences::Preferences;
use crate::settings::Settings;

impl App {
    /// Post-view setup: attach the preview pane, apply initial visibility,
    /// CSS and shell state, and sync editor/preview.
    fn finish_init(
        &mut self,
        widgets: &AppWidgets,
        root: &<Self as Component>::Root,
        sender: &ComponentSender<Self>,
    ) {
        widgets.paned.set_end_child(Some(&self.web_view));
        center_paned(&widgets.paned);

        self.web_view
            .set_visible(self.settings.view_mode.shows_preview());
        self.apply_editor_css();
        self.reload_shell();

        let buffer = self.buffer.clone();
        self.sync_initial_state(root, &buffer, sender);
    }
}

#[relm4::component(pub)]
impl SimpleComponent for App {
    type Init = Option<gio::File>;
    type Input = Msg;
    type Output = ();

    menu! {
        save_menu: {
            "Save As…" => SaveAsAction,
        },
        primary_menu: {
            section!{
              "Print..." => PrintAction,
            },
            section! {
                "Preferences" => PreferencesAction,
                "About Silk" => AboutAction,
            },
        }
    }

    view! {
        adw::ApplicationWindow {
            set_default_size: (model.settings.window.width, model.settings.window.height),
            set_maximized: model.settings.window.maximized,
            set_fullscreened: model.settings.window.fullscreened,
            #[watch]
            set_title: Some(&model.title()),

            #[local_ref]
            toasts -> adw::ToastOverlay {
                #[wrap(Some)]
                set_child = &adw::ToolbarView {
                    add_top_bar = &adw::HeaderBar {
                        #[wrap(Some)]
                        set_title_widget = &adw::WindowTitle {
                            #[watch]
                            set_title: &model.title(),
                        },

                        pack_start = &gtk::Button {
                            #[wrap(Some)]
                            set_child = &adw::ButtonContent {
                                set_icon_name: "document-new-symbolic",
                                set_label: "New",
                            },
                            set_tooltip_text: Some("New Document (Ctrl+N)"),
                            set_action_name: Some("win.new"),
                        },

                        pack_start = &gtk::Button {
                            #[wrap(Some)]
                            set_child = &adw::ButtonContent {
                                set_icon_name: "document-open-symbolic",
                                set_label: "Open",
                            },
                            set_tooltip_text: Some("Open… (Ctrl+O)"),
                            set_action_name: Some("win.open"),
                        },

                        pack_start = &adw::SplitButton {
                            #[wrap(Some)]
                            set_child = &adw::ButtonContent {
                                set_icon_name: "document-save-symbolic",
                                set_label: "Save",
                            },
                            set_tooltip_text: Some("Save (Ctrl+S)"),
                            set_dropdown_tooltip: "More Save Options",
                            set_menu_model: Some(&save_menu),
                            set_action_name: Some("win.save"),
                        },

                        pack_end = &gtk::MenuButton {
                            set_icon_name: "open-menu-symbolic",
                            set_tooltip_text: Some("Main Menu"),
                            set_primary: true,
                            set_menu_model: Some(&primary_menu),
                        },
                        pack_end = &gtk::MenuButton {
                            #[wrap(Some)]
                            set_child = &adw::ButtonContent {
                                set_icon_name: "view-dual-symbolic",
                                set_label: "View",
                            },
                            set_tooltip_text: Some("View Options"),
                            set_popover: Some(&view_popover),
                        },
                    },

                    #[wrap(Some)]
                    #[name = "paned"]
                    set_content = &gtk::Paned {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_wide_handle: true,
                        set_resize_start_child: true,
                        set_resize_end_child: true,
                        set_shrink_start_child: false,
                        set_shrink_end_child: false,
                        set_position: model.settings.window.width / 2,

                        set_end_child: Some(&web_view),

                        // The editor pane: its own `ToolbarView` so the optional formatting
                        // toolbar sits in the editor only (never in the preview)
                        #[wrap(Some)]
                        set_start_child = &adw::ToolbarView {
                            set_hexpand: true,
                            set_vexpand: true,
                            set_bottom_bar_style: adw::ToolbarStyle::Flat,
                            #[watch]
                            set_visible: model.settings.view_mode.shows_editor(),
                            #[watch]
                            set_reveal_bottom_bars: model.settings.format_toolbar,
                            add_top_bar: model.search.widget(),
                            add_bottom_bar: &format_clip,

                            #[wrap(Some)]
                            set_content = &gtk::ScrolledWindow {
                                set_vadjustment: Some(&model.editor_vert_adj),
                                set_hexpand: true,
                                set_vexpand: true,

                                #[local_ref]
                                editor_view -> sourceview5::View {
                                    set_buffer: Some(&model.buffer),
                                    #[watch]
                                    set_show_line_numbers: model.settings.line_numbers,
                                    set_monospace: true,
                                    set_wrap_mode: gtk::WrapMode::WordChar,
                                    set_auto_indent: true,
                                    set_indent_on_tab: true,
                                    #[watch]
                                    set_insert_spaces_instead_of_tabs: model.settings.indent_spaces,
                                    #[watch]
                                    set_tab_width: model.settings.indent_width,
                                    set_top_margin: 16,
                                    set_bottom_margin: 16,
                                    set_left_margin: 16,
                                    set_right_margin: 16,
                                    add_css_class: "silk-editor",
                                },
                            },
                        },
                    },
                },
            },
        }
    }

    // Widgets the macro does not manage are synced after every update
    fn post_view() {
        model
            .web_view
            .set_visible(model.settings.view_mode.shows_preview());
        model.controls.sync(&model.settings);
        model.sync_save_action();
        model.sync_format_actions();
        model.sync_search_actions();
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let settings = Settings::load();

        adw::StyleManager::default().set_color_scheme(settings.color_scheme.to_adw());

        let buffer = build_buffer(&sender);
        let editor_view = sourceview5::View::new();
        let search = search::build(&sender, &buffer, &editor_view);
        format::connect_list_continuation(&editor_view, &buffer);
        let spelling = spelling::build(&sender, &buffer, &editor_view, &settings);
        connect_style_changes(&sender);

        let (gutter_style_manager, gutter_style_dir) = setup_gutter_style_manager();

        let preview_base = Rc::new(RefCell::new(preview::base_uri(None)));
        let web_view = preview::build_preview(&sender, Rc::clone(&preview_base));
        let editor_css = appearance::build_editor_css();
        let toasts = adw::ToastOverlay::new();
        let (view_popover, controls) = view_menu::build_view_popover(&sender, &settings);
        let editor_vert_adj = scroll::build_editor_adjustment(&sender);
        format::register_icons();
        let format_bar = format::build_format_toolbar(&buffer, &editor_view);
        let format_clip = clip_horizontally(&format_bar);
        let preferences = Preferences::builder()
            .launch(settings.clone())
            .forward(sender.input_sender(), Msg::SettingsChanged);

        let mut model = App {
            window: root.clone(),
            toasts: toasts.clone(),
            buffer: buffer.clone(),
            web_view: web_view.clone(),
            print_operation: None,
            gutter_style_manager,
            gutter_style_dir,
            editor_view: editor_view.clone(),
            editor_css,
            editor_vert_adj,
            sync: scroll::ScrollSync::default(),
            preferences,
            search,
            spelling,
            controls,
            settings,
            file: None,
            dirty: false,
            preview_ready: false,
            preview_base,
        };

        register_app_icons();

        let widgets = view_output!();

        model.finish_init(&widgets, &root, &sender);

        if let Some(file) = init {
            super::file::load_file(file, sender);
        }

        ComponentParts { model, widgets }
    }

    // The main message dispatch function, called whenever the component receives a message
    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>) {
        match msg {
            Msg::BufferChanged => {
                self.dirty = self.buffer.is_modified();
                self.push_preview();
            }
            Msg::PreviewLoaded => {
                self.preview_ready = true;
                self.push_preview();
            }
            Msg::Request(action) => {
                if self.dirty {
                    self.confirm_discard(action, &sender);
                } else {
                    self.perform(action, &sender);
                }
            }
            Msg::StyleChanged => self.apply_editor_css(),
            Msg::Perform(action) => self.perform(action, &sender),
            msg @ (Msg::Save(_)
            | Msg::SaveAs(_)
            | Msg::SaveTo(_, _)
            | Msg::Saved(_, _)
            | Msg::SaveFailed(_)
            | Msg::Loaded(_, _)) => self.update_file(msg, &sender),
            msg @ (Msg::EditorScrolled(_) | Msg::PreviewScrolled(_)) => self.update_scroll(&msg),
            msg @ (Msg::SetViewMode(_)
            | Msg::SetColorScheme(_)
            | Msg::SetEditorBackground(_)
            | Msg::SetPreviewBackground(_)
            | Msg::SetSpellCheck(_)
            | Msg::SetSpellLanguage(_)
            | Msg::SettingsChanged(_)) => self.update_settings(msg),
            msg @ (Msg::ShowPreferences | Msg::ShowAbout | Msg::Toast(_)) => self.update_ui(msg),
            Msg::Print => self.print(&sender),
            msg @ (Msg::PrintFinished | Msg::PrintFailed(_)) => self.update_print(msg),
            Msg::Format(kind) => self.update_format(kind),
            Msg::Search(command) => self.update_search(command),
            Msg::InsertImage => self.show_image_dialog(&sender),
            Msg::ImageChosen(file) => self.insert_image_file(&file),
        }
    }
}
