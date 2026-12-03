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
