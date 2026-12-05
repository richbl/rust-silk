//! Markdown link insertion

use super::{
    Edit,
    line::{collect, trim_selection},
};

const URL_PLACEHOLDER: &str = "url";

/// Turn the selection into a link. Selected text becomes the label (with the URL slot selected for
/// typing), while a selected URL becomes the target (with the cursor in the empty label)
pub(super) fn insert(chars: &[char], start: usize, end: usize) -> Edit {
    let (start, end) = trim_selection(chars, start, end);

    if start == end {
        return Edit {
            start,
            end,
            replacement: format!("[]({URL_PLACEHOLDER})"),
            selection: (start + 1, start + 1),
        };
    }

    let text = collect(&chars[start..end]);

    if looks_like_url(&text) {
        return Edit {
            start,
            end,
            replacement: format!("[]({text})"),
            selection: (start + 1, start + 1),
        };
    }

    let url_start = start + 1 + text.chars().count() + 2;
    Edit {
        start,
        end,
        replacement: format!("[{text}]({URL_PLACEHOLDER})"),
        selection: (url_start, url_start + URL_PLACEHOLDER.len()),
    }
}

/// Is this text a bare web address?
fn looks_like_url(text: &str) -> bool {
    (text.starts_with("http://") || text.starts_with("https://"))
        && !text.chars().any(char::is_whitespace)
}

#[cfg(test)]
mod tests {

    use crate::app::FormatKind;
    use crate::app::format::edit::tests::{picked, run, sel};

    #[test]
    fn link_wraps_the_selection_and_selects_the_url_placeholder() {
        let text = "see docs now";
        let (out, s) = run(FormatKind::Link, text, sel(text, "docs"));
        assert_eq!(out, "see [docs](url) now");
        assert_eq!(picked(&out, s), "url");
    }

    #[test]
    fn link_uses_a_selected_url_as_the_target() {
        let text = "go https://example.com now";
        let (out, s) = run(FormatKind::Link, text, sel(text, "https://example.com"));
        assert_eq!(out, "go [](https://example.com) now");
        assert_eq!(s, (4, 4));
    }

    #[test]
    fn link_without_selection_inserts_a_template() {
        let (out, s) = run(FormatKind::Link, "ab", (1, 1));
        assert_eq!(out, "a[](url)b");
        assert_eq!(s, (2, 2));
    }

    #[test]
    fn link_placeholder_selection_is_correct_after_multibyte_text() {
        let text = "voilà été";
        let (out, s) = run(FormatKind::Link, text, sel(text, "été"));
        assert_eq!(out, "voilà [été](url)");
        assert_eq!(picked(&out, s), "url");
    }
}
