//! Synchronized scrolling between the editor and the preview windows

use relm4::gtk::{self, gio};
use relm4::prelude::*;
use webkit6::prelude::*;
use webkit6::{UserContentInjectedFrames, UserContentManager, UserScript, UserScriptInjectionTime};

use super::{App, Msg};

// Ignore echoes smaller than this (fraction of the scroll range)
const EPSILON: f64 = 0.002;

// Name of the script message handler: registered on the content manager, listened to on the
// Rust side, and posted to by `REPORT_SCRIPT`
const MESSAGE_HANDLER: &str = "scroll";

// Reports the page's scroll fraction (0.0..=1.0) back to the app
const REPORT_SCRIPT: &str = r"
window.addEventListener('scroll', () => {
  const range = document.documentElement.scrollHeight - window.innerHeight;
  window.webkit.messageHandlers.scroll.postMessage(range > 0 ? window.scrollY / range : 0);
}, { passive: true });
";

/// Where a pane must be scrolled to, as a fraction (0.0..=1.0) of its scroll range
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum ScrollTarget {
    Editor(f64),
    Preview(f64),
}

/// The position both panes were last synchronized to, used to suppress echo events
#[derive(Debug, Default)]
pub(super) struct ScrollSync {
    position: f64,
}

impl ScrollSync {
    pub(super) fn handle(&mut self, enabled: bool, msg: &Msg) -> Option<ScrollTarget> {
        if !enabled {
            return None;
        }
        match *msg {
            Msg::EditorScrolled(f) if self.moved_to(f) => Some(ScrollTarget::Preview(f)),
            Msg::PreviewScrolled(f) if self.moved_to(f) => Some(ScrollTarget::Editor(f)),
            _ => None,
        }
    }

    fn moved_to(&mut self, f: f64) -> bool {
        let moved = (f - self.position).abs() > EPSILON;
        if moved {
            self.position = f;
        }
        moved
    }
}

// Scroll position as a fraction of the scrollable range
fn fraction_of(value: f64, upper: f64, page_size: f64) -> f64 {
    let range = upper - page_size;
    if range > 0.0 {
        (value / range).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

// Adjustment value for a fraction of the scrollable range
fn value_for_fraction(fraction: f64, upper: f64, page_size: f64) -> f64 {
    fraction.clamp(0.0, 1.0) * (upper - page_size).max(0.0)
}

// JavaScript that scrolls the preview page to a fraction of its scrollable range
fn preview_scroll_script(fraction: f64) -> String {
    format!(
        "window.scrollTo(0, {fraction} * \
         (document.documentElement.scrollHeight - window.innerHeight));"
    )
}

/// Current scroll position of an adjustment as a fraction of its range
pub(super) fn fraction(adj: &gtk::Adjustment) -> f64 {
    fraction_of(adj.value(), adj.upper(), adj.page_size())
}

/// Create the editor's vertical adjustment and report user scrolling to the app
pub(super) fn build_editor_adjustment(sender: &ComponentSender<App>) -> gtk::Adjustment {
    let adj = gtk::Adjustment::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let sender = sender.clone();
    adj.connect_value_changed(move |adj| sender.input(Msg::EditorScrolled(fraction(adj))));
    adj
}

/// Create the content manager that injects the scroll reporter into the preview page
pub(super) fn build_content_manager(sender: &ComponentSender<App>) -> UserContentManager {
    let manager = UserContentManager::new();
    manager.register_script_message_handler(MESSAGE_HANDLER, None);

    let sender = sender.clone();
    manager.connect_script_message_received(Some(MESSAGE_HANDLER), move |_, value| {
        sender.input(Msg::PreviewScrolled(value.to_double()));
    });

    manager.add_script(&UserScript::new(
        REPORT_SCRIPT,
        UserContentInjectedFrames::TopFrame,
        UserScriptInjectionTime::Start,
        &[],
        &[],
    ));
    manager
}

impl App {
    // Handle scroll events from either pane, ignoring echoes of our own scrolling
    pub(super) fn update_scroll(&mut self, msg: &Msg) {
        match self.sync.handle(self.settings.sync_scroll, msg) {
            Some(ScrollTarget::Preview(f)) => {
                self.web_view.evaluate_javascript(
                    &preview_scroll_script(f),
                    None,
                    None,
                    None::<&gio::Cancellable>,
                    |_| {},
                );
            }
            Some(ScrollTarget::Editor(f)) => {
                let adj = &self.editor_vert_adj;
                adj.set_value(value_for_fraction(f, adj.upper(), adj.page_size()));
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests;
