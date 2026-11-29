//! The View popover: layout and appearance radios, custom-background checkboxes

use std::rc::Rc;

use relm4::adw::prelude::*;
use relm4::gtk;
use relm4::prelude::*;

use super::{App, Msg};
use crate::settings::{ColorScheme, Settings, ViewMode};

// Controls living in the View popover; kept so they can be re-synced when settings change
// from the Preferences dialog
pub(super) struct ViewControls {
    layout: Vec<gtk::CheckButton>,
    scheme: Vec<gtk::CheckButton>,
    editor_background: gtk::CheckButton,
    preview_background: gtk::CheckButton,
}

impl ViewControls {
    // `set_active` only emits when the value actually changes
    pub(super) fn sync(&self, settings: &Settings) {
        self.layout[settings.view_mode.index() as usize].set_active(true);
        self.scheme[settings.color_scheme.index() as usize].set_active(true);
        self.editor_background
            .set_active(settings.editor_background.enabled);
        self.preview_background
            .set_active(settings.preview_background.enabled);
    }
}

// Create a section heading ('GTK4')
fn section_heading(parent: &gtk::Box, text: &str) {
    let heading = gtk::Label::new(Some(text));
    heading.set_halign(gtk::Align::Start);
    heading.add_css_class("heading");
    parent.append(&heading);
}

// Create a group of radio buttons (a heading plus one `CheckButton` per option)
fn radio_group(
    parent: &gtk::Box,
    heading: &str,
    labels: &[&str],
    active: usize,
    on_select: impl Fn(usize) + 'static,
) -> Vec<gtk::CheckButton> {
    section_heading(parent, heading);

    let mut buttons: Vec<gtk::CheckButton> = Vec::with_capacity(labels.len());
    for (i, label) in labels.iter().enumerate() {
        let button = gtk::CheckButton::with_label(label);
        if let Some(first) = buttons.first() {
            button.set_group(Some(first));
        }
        button.set_active(i == active);
        parent.append(&button);
        buttons.push(button);
    }

    // Connect last so building the group emits nothing
    let on_select = Rc::new(on_select);
    for (i, button) in buttons.iter().enumerate() {
        let on_select = Rc::clone(&on_select);
        button.connect_toggled(move |b| {
            if b.is_active() {
                on_select(i);
            }
        });
    }
    buttons
}

// Create an independent on/off item
fn check_item(
    parent: &gtk::Box,
    label: &str,
    active: bool,
    on_toggle: impl Fn(bool) + 'static,
) -> gtk::CheckButton {
    let button = gtk::CheckButton::with_label(label);
    button.set_active(active);
    // Connect last so building the item emits nothing
    button.connect_toggled(move |b| on_toggle(b.is_active()));
    parent.append(&button);
    button
}

fn build_layout_controls(
    content: &gtk::Box,
    sender: &ComponentSender<App>,
    settings: &Settings,
) -> Vec<gtk::CheckButton> {
    let s = sender.clone();
    radio_group(
        content,
        "Layout",
        &ViewMode::LABELS,
        settings.view_mode.index() as usize,
        move |i| {
            if let Ok(i) = u32::try_from(i) {
                s.input(Msg::SetViewMode(ViewMode::from_index(i)));
            }
        },
    )
}

fn build_appearance_controls(
    content: &gtk::Box,
    sender: &ComponentSender<App>,
    settings: &Settings,
) -> Vec<gtk::CheckButton> {
    content.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    let s = sender.clone();
    radio_group(
        content,
        "Appearance",
        &ColorScheme::LABELS,
        settings.color_scheme.index() as usize,
        move |i| {
            if let Ok(i) = u32::try_from(i) {
                s.input(Msg::SetColorScheme(ColorScheme::from_index(i)));
            }
        },
    )
}

fn build_background_controls(
    content: &gtk::Box,
    sender: &ComponentSender<App>,
    settings: &Settings,
) -> (gtk::CheckButton, gtk::CheckButton) {
    content.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    section_heading(content, "Custom Backgrounds");

    let s = sender.clone();
    let editor_background = check_item(
        content,
        "Editor",
        settings.editor_background.enabled,
        move |on| s.input(Msg::SetEditorBackground(on)),
    );

    let s = sender.clone();
    let preview_background = check_item(
        content,
        "Preview",
        settings.preview_background.enabled,
        move |on| s.input(Msg::SetPreviewBackground(on)),
    );

    (editor_background, preview_background)
}

fn append_choose_colors_button(
    content: &gtk::Box,
    popover: &gtk::Popover,
    sender: &ComponentSender<App>,
) {
    let label = gtk::Label::new(Some("Choose Colors…"));
    label.set_halign(gtk::Align::Start);

    let colors = gtk::Button::new();
    colors.set_child(Some(&label));
    colors.add_css_class("flat");

    let s = sender.clone();
    let weak = popover.downgrade();
    colors.connect_clicked(move |_| {
        if let Some(popover) = weak.upgrade() {
            popover.popdown();
        }
        s.input(Msg::ShowPreferences);
    });

    content.append(&colors);
}

// Convert settings into the View popover
pub(super) fn build_view_popover(
    sender: &ComponentSender<App>,
    settings: &Settings,
) -> (gtk::Popover, ViewControls) {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 6);
    content.set_margin_all(12);

    let popover = gtk::Popover::new();
    let layout = build_layout_controls(&content, sender, settings);
    let scheme = build_appearance_controls(&content, sender, settings);
    let (editor_background, preview_background) =
        build_background_controls(&content, sender, settings);

    append_choose_colors_button(&content, &popover, sender);

    popover.set_child(Some(&content));
    (
        popover,
        ViewControls {
            layout,
            scheme,
            editor_background,
            preview_background,
        },
    )
}
