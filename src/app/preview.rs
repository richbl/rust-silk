//! Markdown preview: the web view, its shell page and live updates

use relm4::adw::prelude::*;
use relm4::gtk::{self, gdk, gio};
use relm4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use webkit6::WebView;
use webkit6::prelude::*;

use super::{App, Msg};
use crate::fonts;
use crate::render::{markdown_to_html, shell_html, with_font, with_image_policy};
use crate::settings::parse_color;

/// The base URI of the preview page: the document's folder, so that relative image paths resolve
/// against it. This guarantees that an unsaved document (or one that isn't a local file), which
/// uses the filesystem root, will still work
pub(super) fn base_uri(file: Option<&gio::File>) -> String {
    file.and_then(gio::File::parent)
        .filter(|dir| dir.has_uri_scheme("file"))
        .map_or_else(|| ROOT_URI.to_owned(), |dir| directory_uri(&dir.uri()))
}

const ROOT_URI: &str = "file:///";

// A directory URI with the trailing slash that makes relative paths resolve inside it
fn directory_uri(uri: &str) -> String {
    if uri.ends_with('/') {
        uri.to_owned()
    } else {
        format!("{uri}/")
    }
}

// Is `target` a `#fragment` link within the page that is currently shown?
fn is_same_page_link(target: &str, current: Option<&str>) -> bool {
    let Some((page, _)) = target.split_once('#') else {
        return false;
    };

    current.is_some_and(|current| current.split('#').next() == Some(page))
}

impl App {
    // Reload the preview if the document moved to a different folder, so its images still resolve
    pub(super) fn sync_preview_base(&mut self) {
        let base = base_uri(self.file.as_ref());

        if base != *self.preview_base.borrow() {
            self.preview_base.replace(base);
            self.reload_shell();
        }
    }

    // Update the preview with the current editor text when ready
    pub(super) fn push_preview(&self) {
        if !self.preview_ready {
            return;
        }
        let html = markdown_to_html(&self.text());
        if let Ok(literal) = serde_json::to_string(&html) {
            let script = format!("document.getElementById('content').innerHTML = {literal};");
            self.web_view.evaluate_javascript(
                &script,
                None,
                None,
                None::<&gio::Cancellable>,
                |_| {},
            );
        }
    }

    // Reload the preview shell with the current appearance settings
    pub(super) fn reload_shell(&mut self) {
        self.preview_ready = false;
        let background = self.settings.preview_background.active_color();
        let rgba = background
            .and_then(parse_color)
            .unwrap_or(gdk::RGBA::new(0.0, 0.0, 0.0, 0.0));
        self.web_view.set_background_color(&rgba);

        let font = fonts::renderable_font(&self.settings.font, &self.web_view.pango_context());
        let font = font.as_ref().map(fonts::css_declarations);

        let shell = with_image_policy(
            shell_html(self.settings.color_scheme, background),
            self.settings.remote_images,
        );
        self.web_view.load_html(
            &with_font(shell, font.as_deref()),
            Some(self.preview_base.borrow().as_str()),
        );
    }
}

// Build the preview web view and handle loading and external links
pub(super) fn build_preview(sender: &ComponentSender<App>, base: Rc<RefCell<String>>) -> WebView {
    let manager = super::scroll::build_content_manager(sender);
    let web_view = WebView::builder().user_content_manager(&manager).build();
    web_view.set_hexpand(true);
    web_view.set_vexpand(true);

    // Scripts in page markup never run; the app's own injected scripts will
    if let Some(settings) = WebViewExt::settings(&web_view) {
        settings.set_enable_javascript_markup(false);
    }

    let sender = sender.clone();
    web_view.connect_load_changed(move |_, event| {
        if event == webkit6::LoadEvent::Finished {
            sender.input(Msg::PreviewLoaded);
        }
    });

    web_view.connect_decide_policy(move |web_view, decision, kind| {
        handle_navigation_policy(web_view, decision, kind, &base.borrow())
    });

    // Remove the menu entries that have no value in a preview
    web_view.connect_context_menu(|_, menu, _| {
        use webkit6::ContextMenuAction as Action;

        for item in menu.items() {
            if matches!(
                item.stock_action(),
                Action::GoBack | Action::GoForward | Action::Stop | Action::Reload
            ) {
                menu.remove(&item);
            }
        }
        menu.n_items() == 0
    });

    web_view
}

// Keep fragment links in WebKit, block history/reload navigation, and open other clicked links
// externally
fn handle_navigation_policy(
    web_view: &WebView,
    decision: &webkit6::PolicyDecision,
    kind: webkit6::PolicyDecisionType,
    base: &str,
) -> bool {
    use webkit6::{NavigationPolicyDecision, NavigationType, PolicyDecisionType};

    if !matches!(
        kind,
        PolicyDecisionType::NavigationAction | PolicyDecisionType::NewWindowAction
    ) {
        return false;
    }

    let Some(nav) = decision.downcast_ref::<NavigationPolicyDecision>() else {
        return false;
    };

    let Some(action) = nav.navigation_action() else {
        return false;
    };

    let uri = action.request().and_then(|r| r.uri());

    match action.navigation_type() {

        NavigationType::LinkClicked => {}
        NavigationType::Other if uri.as_ref().is_some_and(|u| u.as_str() == base) => {
            return false;
        }
        _ => {
            decision.ignore();
            return true;
        }
    }

    if let Some(uri) = uri {
        // Links within the page (such as footnote references) are good
        if is_same_page_link(&uri, web_view.uri().as_deref()) {
            return false;
        }

        gtk::UriLauncher::new(&uri).launch(None::<&gtk::Window>, None::<&gio::Cancellable>, |_| {});
    }

    decision.ignore();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsaved_documents_use_the_filesystem_root() {
        assert_eq!(base_uri(None), "file:///");
    }

    #[test]
    fn saved_documents_use_their_folder_with_a_trailing_slash() {
        let file = gio::File::for_path("/home/user/notes/doc.md");
        assert_eq!(base_uri(Some(&file)), "file:///home/user/notes/");
    }

    #[test]
    fn documents_in_the_root_folder_keep_a_single_slash() {
        let file = gio::File::for_path("/doc.md");
        assert_eq!(base_uri(Some(&file)), "file:///");
    }

    #[test]
    fn non_local_documents_fall_back_to_the_root() {
        let file = gio::File::for_uri("https://example.com/docs/doc.md");
        assert_eq!(base_uri(Some(&file)), "file:///");
    }

    #[test]
    fn directory_uris_always_end_with_a_slash() {
        assert_eq!(directory_uri("file:///a/b"), "file:///a/b/");
        assert_eq!(directory_uri("file:///a/b/"), "file:///a/b/");
    }

    #[test]
    fn fragment_links_on_the_current_page_are_recognized() {
        let page = Some("file:///a/b/");
        assert!(is_same_page_link("file:///a/b/#fn1", page));
        assert!(is_same_page_link(
            "file:///a/b/#fn1",
            Some("file:///a/b/#top")
        ));
    }

    #[test]
    fn other_links_are_not_same_page_links() {
        let page = Some("file:///a/b/");
        assert!(!is_same_page_link("https://example.com/#top", page));
        assert!(!is_same_page_link("file:///a/b/other.md", page));
        assert!(!is_same_page_link("file:///a/b/#x", None));
    }
}
