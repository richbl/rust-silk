//! Search and replace in the editor, built on `GtkSourceView`'s `SearchContext`
//!
//! The find bar is a `gtk::SearchBar` shown above the editor. `SearchContext` does the matching,
//! highlighting, counting and replacing; this module is the widgets and the glue around it

use super::window::clip_horizontally;
use relm4::gtk::{self, prelude::*};
use relm4::prelude::*;
use sourceview5::prelude::*;

use super::{App, Msg};

/// Window actions for searching: enabled only while the editor pane is visible
pub(super) const ACTIONS: [&str; 4] = [
    "win.find",
    "win.find-replace",
    "win.find-next",
    "win.find-previous",
];

/// A search command, from a keyboard shortcut
#[derive(Debug, Clone, Copy)]
pub enum SearchCommand {
    Find,
    Replace,
    Next,
    Previous,
}

/// The find bar and the search state behind it
pub(super) struct Search {
    bar: gtk::SearchBar,
    entry: gtk::SearchEntry,
    replace_toggle: gtk::ToggleButton,
    context: sourceview5::SearchContext,
    view: sourceview5::View,
}

impl Search {
    /// The widget to place above the editor
    pub(super) fn widget(&self) -> &gtk::SearchBar {
        &self.bar
    }

    fn show(&self, replace: bool) {
        let was_open = self.bar.is_search_mode();
        let buffer = self.context.buffer();

        if let Some((start, end)) = buffer.selection_bounds() {
            let selected = buffer.text(&start, &end, false);
            if !selected.is_empty() && !selected.contains('\n') {
                self.entry.set_text(&selected);
            }
        }

        if replace {
            self.replace_toggle.set_active(true);
        } else if !was_open {
            self.replace_toggle.set_active(false);
        }

        self.bar.set_search_mode(true);
        self.entry.grab_focus();
        self.entry.select_region(0, -1);
    }

    // Toggle the bar: close it if it's already open, otherwise open it. Replace (Ctrl+H) closes
    // only if the replace row is already showing, so Ctrl+H on an open find-only bar adds the
    // replace row instead of dismissing the bar
    fn toggle(&self, replace: bool) {
        let replace_showing = self.replace_toggle.is_active();

        if self.bar.is_search_mode() && (!replace || replace_showing) {
            self.bar.set_search_mode(false);
        } else {
            self.show(replace);
        }
    }

    // Jump to the next or previous match, or open the bar if there is nothing to search for yet
    fn step_or_show(&self, forward: bool) {
        if self.entry.text().is_empty() {
            self.show(false);
        } else {
            step(&self.context, &self.view, forward);
        }
    }
}

/// Build the find bar and its search context for `buffer`
pub(super) fn build(
    sender: &ComponentSender<App>,
    buffer: &sourceview5::Buffer,
    view: &sourceview5::View,
) -> Search {
    let settings = sourceview5::SearchSettings::new();
    settings.set_wrap_around(true);

    let context = sourceview5::SearchContext::new(buffer, Some(&settings));
    // Matches are only highlighted while the bar is open
    context.set_highlight(false);

    let widgets = SearchWidgets::build(&settings);

    connect_search_entry(&widgets.entry, &context, view);
    connect_status(&widgets.status, &widgets.entry, &context);
    connect_bar(&widgets.bar, &context, view);
    connect_navigation(&widgets, &context, view);
    connect_replacement(sender, &widgets, &context, view);

    Search {
        bar: widgets.bar,
        entry: widgets.entry,
        replace_toggle: widgets.replace_toggle,
        context,
        view: view.clone(),
    }
}

// The text for the match counter: "3 of 12", "No matches", and so on...
struct SearchWidgets {
    bar: gtk::SearchBar,
    entry: gtk::SearchEntry,
    status: gtk::Label,
    previous: gtk::Button,
    next: gtk::Button,
    replace_toggle: gtk::ToggleButton,
    replace_entry: gtk::Entry,
    replace: gtk::Button,
    replace_all: gtk::Button,
}

impl SearchWidgets {
    fn build(settings: &sourceview5::SearchSettings) -> Self {
        let entry = gtk::SearchEntry::builder()
            .hexpand(true)
            .placeholder_text("Search")
            .width_chars(8)
            .build();

        let status = gtk::Label::builder()
            .css_classes(["dim-label", "numeric"])
            .xalign(1.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(18) // fits "Invalid expression" at natural size
            .build();

        let previous = icon_button("go-up-symbolic", "Previous Match (Shift+F3)");
        let next = icon_button("go-down-symbolic", "Next Match (F3)");

        let replace_toggle = gtk::ToggleButton::builder()
            .icon_name("edit-find-replace-symbolic")
            .tooltip_text("Replace (Ctrl+H)")
            .css_classes(["flat"])
            .build();

        let find_row = build_find_row(settings, &entry, &status, &previous, &next, &replace_toggle);
        let (replace_entry, replace, replace_all, replace_row) = build_replace_row(&replace_toggle);

        let search_content = gtk::Box::new(gtk::Orientation::Vertical, 6);
        search_content.set_hexpand(true);
        search_content.append(&find_row);
        search_content.append(&replace_row);

        let bar = gtk::SearchBar::builder()
            .child(&clip_horizontally(&search_content))
            .show_close_button(false)
            .build();

        bar.add_css_class("silk-find-bar");

        // Escape closes the bar from the find entry
        bar.connect_entry(&entry);

        Self {
            bar,
            entry,
            status,
            previous,
            next,
            replace_toggle,
            replace_entry,
            replace,
            replace_all,
        }
    }
}

// Build the row of widgets for finding: entry, match counter, navigation buttons, options, and
// the replace toggle
fn build_find_row(
    settings: &sourceview5::SearchSettings,
    entry: &gtk::SearchEntry,
    status: &gtk::Label,
    previous: &gtk::Button,
    next: &gtk::Button,
    replace_toggle: &gtk::ToggleButton,
) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    row.append(entry);
    row.append(status);
    row.append(previous);
    row.append(next);
    row.append(&options_button(settings));
    row.append(replace_toggle);
    row
}

// Build the row of widgets for replacing: entry, replace buttons, and a toggle to show/hide it
fn build_replace_row(
    replace_toggle: &gtk::ToggleButton,
) -> (gtk::Entry, gtk::Button, gtk::Button, gtk::Box) {
    let entry = gtk::Entry::builder()
        .hexpand(true)
        .primary_icon_name("edit-find-replace-symbolic")
        .placeholder_text("Replace")
        .width_chars(8)
        .build();
    let replace = gtk::Button::with_label("Replace");
    let replace_all = gtk::Button::with_label("Replace All");

    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    row.append(&entry);
    row.append(&replace);
    row.append(&replace_all);
    replace_toggle
        .bind_property("active", &row, "visible")
        .sync_create()
        .build();

    (entry, replace, replace_all, row)
}

// A button with an icon and a tooltip, but no text or border, for the find bar
fn icon_button(icon: &str, tooltip: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .css_classes(["flat"])
        .build()
}

// The search options (bound straight to the search settings)
fn options_button(settings: &sourceview5::SearchSettings) -> gtk::MenuButton {
    let options = gtk::Box::new(gtk::Orientation::Vertical, 6);

    for (label, property) in [
        ("Match Case", "case-sensitive"),
        ("Whole Words", "at-word-boundaries"),
        ("Regular Expression", "regex-enabled"),
    ] {
        let check = gtk::CheckButton::with_label(label);
        check
            .bind_property("active", settings, property)
            .bidirectional()
            .sync_create()
            .build();
        options.append(&check);
    }

    let popover = gtk::Popover::builder().child(&options).build();
    popover.add_css_class("silk-find-bar-options");

    gtk::MenuButton::builder()
        .icon_name("view-more-symbolic")
        .tooltip_text("Search Options")
        .popover(&popover)
        .css_classes(["flat"])
        .build()
}

// Typing in the find entry updates the search text and jumps to the first match from the cursor
// Enter (or Down, or Ctrl+G) goes to the next match
fn connect_search_entry(
    entry: &gtk::SearchEntry,
    context: &sourceview5::SearchContext,
    view: &sourceview5::View,
) {
    entry.connect_search_changed({
        let (context, view) = (context.clone(), view.clone());
        move |entry| {
            let text = entry.text();
            context
                .settings()
                .set_search_text((!text.is_empty()).then_some(text.as_str()));

            // Start at the beginning of the selection so the current match stays current while
            // typing extends it
            let buffer = context.buffer();
            let (start, _) = cursor_bounds(&buffer);
            if let Some((match_start, match_end, _)) = context.forward(&start) {
                select(&buffer, &view, &match_start, &match_end);
            }
        }
    });

    entry.connect_activate({
        let (context, view) = (context.clone(), view.clone());
        move |_| step(&context, &view, true)
    });
    entry.connect_next_match({
        let (context, view) = (context.clone(), view.clone());
        move |_| step(&context, &view, true)
    });
    entry.connect_previous_match({
        let (context, view) = (context.clone(), view.clone());
        move |_| step(&context, &view, false)
    });
}

// Keep the match counter and the entry's error styling up to date
fn connect_status(
    status: &gtk::Label,
    entry: &gtk::SearchEntry,
    context: &sourceview5::SearchContext,
) {
    let update = {
        let (status, entry, context) = (status.clone(), entry.clone(), context.clone());
        move || update_status(&status, &entry, &context)
    };

    context.connect_occurrences_count_notify({
        let update = update.clone();
        move |_| update()
    });
    context.connect_regex_error_notify({
        let update = update.clone();
        move |_| update()
    });
    // The "n of m" position follows the selection
    context
        .buffer()
        .connect_cursor_position_notify(move |_| update());
}

// Highlight matches only while the bar is open, and hand focus back to the editor when it closes
fn connect_bar(
    bar: &gtk::SearchBar,
    context: &sourceview5::SearchContext,
    view: &sourceview5::View,
) {
    let (context, view) = (context.clone(), view.clone());

    bar.connect_search_mode_enabled_notify(move |bar| {
        let open = bar.is_search_mode();
        context.set_highlight(open);

        if !open {
            view.grab_focus();
        }
    });
}

// The selection, or an empty range at the cursor
fn cursor_bounds(buffer: &sourceview5::Buffer) -> (gtk::TextIter, gtk::TextIter) {
    buffer.selection_bounds().unwrap_or_else(|| {
        let cursor = buffer.iter_at_offset(buffer.cursor_position());
        (cursor, cursor)
    })
}

// Select a match and scroll it into view, leaving the cursor at its end
fn select(
    buffer: &sourceview5::Buffer,
    view: &sourceview5::View,
    start: &gtk::TextIter,
    end: &gtk::TextIter,
) {
    buffer.select_range(end, start);

    let mut at = *start;
    view.scroll_to_iter(&mut at, 0.1, false, 0.0, 0.0);
}

// Select the next match after the selection, or the previous one before it (wrapping around)
fn step(context: &sourceview5::SearchContext, view: &sourceview5::View, forward: bool) {
    let buffer = context.buffer();
    let (start, end) = cursor_bounds(&buffer);

    let found = if forward {
        context.forward(&end)
    } else {
        context.backward(&start)
    };

    if let Some((match_start, match_end, _)) = found {
        select(&buffer, view, &match_start, &match_end);
    }
}

// Replace the selected match (if the selection is one), then move on to the next
fn replace_current(
    context: &sourceview5::SearchContext,
    view: &sourceview5::View,
    replacement: &str,
    sender: &ComponentSender<App>,
) {
    let buffer = context.buffer();

    if let Some((mut start, mut end)) = buffer.selection_bounds()
        && context.occurrence_position(&start, &end) > 0
    {
        if let Err(error) = context.replace(&mut start, &mut end, replacement) {
            sender.input(Msg::Toast(format!(
                "Could not replace: {}",
                error.message()
            )));
            return;
        }
        // Continue after the replacement, so it can't match itself again
        buffer.place_cursor(&end);
    }

    step(context, view, true);
}

// Replace every match (one undo step), and say how many there were
fn replace_everywhere(
    context: &sourceview5::SearchContext,
    replacement: &str,
    sender: &ComponentSender<App>,
) {
    let message = match context.replace_all(replacement) {
        Ok(0) => "No matches to replace".to_owned(),
        Ok(1) => "Replaced 1 match".to_owned(),
        Ok(count) => format!("Replaced {count} matches"),
        Err(error) => format!("Could not replace: {}", error.message()),
    };

    sender.input(Msg::Toast(message));
}

// The text for the match counter: "3 of 12", "No matches", and so on
fn status_text(has_text: bool, regex_error: bool, count: i32, position: i32) -> String {
    if !has_text {
        String::new()
    } else if regex_error {
        "Invalid expression".to_owned()
    } else if count < 0 {
        "…".to_owned() // Still counting
    } else if count == 0 {
        "No matches".to_owned()
    } else if position > 0 {
        format!("{position} of {count}")
    } else if count == 1 {
        "1 match".to_owned()
    } else {
        format!("{count} matches")
    }
}

// Update the match counter and the entry's error styling
fn update_status(
    status: &gtk::Label,
    entry: &gtk::SearchEntry,
    context: &sourceview5::SearchContext,
) {
    let has_text = context.settings().search_text().is_some();
    let regex_error = context.regex_error().is_some();
    let count = context.occurrences_count();
    let position = context
        .buffer()
        .selection_bounds()
        .map_or(0, |(start, end)| context.occurrence_position(&start, &end));

    status.set_text(&status_text(has_text, regex_error, count, position));

    if has_text && (regex_error || count == 0) {
        entry.add_css_class("error");
    } else {
        entry.remove_css_class("error");
    }
}

impl App {
    /// Searching only makes sense while the editor pane is visible
    pub(super) fn sync_search_actions(&self) {
        let enabled = self.settings.view_mode.shows_editor();

        for action in ACTIONS {
            self.window.action_set_enabled(action, enabled);
        }
    }

    /// Run a search command (from a keyboard shortcut)
    pub(super) fn update_search(&self, command: SearchCommand) {
        match command {
            SearchCommand::Find => self.search.toggle(false),
            SearchCommand::Replace => self.search.toggle(true),
            SearchCommand::Next => self.search.step_or_show(true),
            SearchCommand::Previous => self.search.step_or_show(false),
        }
    }
}

// Connect the previous/next buttons to the search context, and the replace buttons to the context
// and the app
fn connect_navigation(
    widgets: &SearchWidgets,
    context: &sourceview5::SearchContext,
    view: &sourceview5::View,
) {
    widgets.previous.connect_clicked({
        let (context, view) = (context.clone(), view.clone());
        move |_| step(&context, &view, false)
    });
    widgets.next.connect_clicked({
        let (context, view) = (context.clone(), view.clone());
        move |_| step(&context, &view, true)
    });
}

// Connect the replace buttons to the search context, and send a toast message for errors or counts
fn connect_replacement(
    sender: &ComponentSender<App>,
    widgets: &SearchWidgets,
    context: &sourceview5::SearchContext,
    view: &sourceview5::View,
) {
    let replace_one = {
        let (context, view, replace_entry, sender) = (
            context.clone(),
            view.clone(),
            widgets.replace_entry.clone(),
            sender.clone(),
        );
        move || replace_current(&context, &view, &replace_entry.text(), &sender)
    };
    widgets.replace_entry.connect_activate({
        let replace_one = replace_one.clone();
        move |_| replace_one()
    });
    widgets.replace.connect_clicked(move |_| replace_one());

    widgets.replace_all.connect_clicked({
        let (context, replace_entry, sender) = (
            context.clone(),
            widgets.replace_entry.clone(),
            sender.clone(),
        );
        move |_| replace_everywhere(&context, &replace_entry.text(), &sender)
    });
}

#[cfg(test)]
mod tests;
