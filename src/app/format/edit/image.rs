//! Markdown image insertion

use std::path::Path;

use super::{
    Edit,
    line::{collect, trim_selection},
    link,
};

/// Insert an image whose address is typed in. Selected text becomes the alt text (with the URL
/// slot selected for typing), while a selected URL becomes the source (with the cursor in the
/// empty alt text)
pub(super) fn insert_address(chars: &[char], start: usize, end: usize) -> Edit {
    // An image is a link with a leading `!`
    let mut edit = link::insert(chars, start, end);
    edit.replacement.insert(0, '!');
    edit.selection = (edit.selection.0 + 1, edit.selection.1 + 1);

    edit
}

/// Insert an image from a file path. Selected text becomes the alt text, otherwise the file's name
/// does; either way the alt text is selected so it can be edited right away
pub(super) fn insert_path(chars: &[char], start: usize, end: usize, path: &str) -> Edit {
    let (start, end) = trim_selection(chars, start, end);

    let alt = if start == end {
        alt_text(path)
    } else {
        collect(&chars[start..end])
    };
    let alt_len = alt.chars().count();

    Edit {
        start,
        end,
        replacement: format!("![{alt}]({})", destination(path)),
        selection: (start + 2, start + 2 + alt_len),
    }
}

// Generate ALT text from a file name: `my_photo-1.png` becomes `my photo 1`
fn alt_text(path: &str) -> String {
    let stem = Path::new(path)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();

    let alt = stem
        .replace(['_', '-'], " ")
        .replace(['[', ']'], "")
        .trim()
        .to_owned();

    if alt.is_empty() {
        "image".to_owned()
    } else {
        alt
    }
}

// A link destination for `path`: written as it is, or in angle brackets when it contains spaces
// or characters that would otherwise end the destination early
fn destination(path: &str) -> String {
    // A literal `%` would otherwise read as the start of an escape sequence
    let path = path.replace('%', "%25");

    if path
        .chars()
        .any(|c| c.is_whitespace() || matches!(c, '(' | ')' | '<' | '>'))
    {
        format!("<{}>", path.replace('<', "%3C").replace('>', "%3E"))
    } else {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::FormatKind;
    use crate::app::format::edit::image_from_path;
    use crate::app::format::edit::tests::{apply_edit_to_text, picked, run, sel};

    // Insert an image from `path` at `selection` in `text`
    fn from_path(text: &str, selection: (usize, usize), path: &str) -> (String, (usize, usize)) {
        apply_edit_to_text(text, &image_from_path(text, selection, path))
    }

    #[test]
    fn address_wraps_the_selection_as_alt_text_and_selects_the_url_slot() {
        let text = "see the logo now";
        let (out, s) = run(FormatKind::Image, text, sel(text, "logo"));
        assert_eq!(out, "see the ![logo](url) now");
        assert_eq!(picked(&out, s), "url");
    }

    #[test]
    fn address_uses_a_selected_url_as_the_source() {
        let text = "go https://example.com/a.png now";
        let (out, s) = run(
            FormatKind::Image,
            text,
            sel(text, "https://example.com/a.png"),
        );
        assert_eq!(out, "go ![](https://example.com/a.png) now");
        assert_eq!(s, (5, 5));
    }

    #[test]
    fn address_without_selection_inserts_a_template() {
        let (out, s) = run(FormatKind::Image, "ab", (1, 1));
        assert_eq!(out, "a![](url)b");
        assert_eq!(s, (3, 3));
    }

    #[test]
    fn path_uses_the_file_name_as_alt_text_and_selects_it() {
        let (out, s) = from_path("", (0, 0), "images/my_photo-1.png");
        assert_eq!(out, "![my photo 1](images/my_photo-1.png)");
        assert_eq!(picked(&out, s), "my photo 1");
    }

    #[test]
    fn path_uses_the_selection_as_alt_text() {
        let text = "a diagram here";
        let (out, s) = from_path(text, sel(text, "diagram"), "d.svg");
        assert_eq!(out, "a ![diagram](d.svg) here");
        assert_eq!(picked(&out, s), "diagram");
    }

    #[test]
    fn path_without_selection_inserts_at_the_cursor() {
        let (out, _) = from_path("ab", (1, 1), "x.png");
        assert_eq!(out, "a![x](x.png)b");
    }

    #[test]
    fn path_with_spaces_or_parentheses_uses_angle_brackets() {
        let (out, _) = from_path("", (0, 0), "my pics/a (1).png");
        assert_eq!(out, "![a (1)](<my pics/a (1).png>)");
    }

    #[test]
    fn path_escapes_angle_brackets_inside_a_destination() {
        assert_eq!(destination("a<b>.png"), "<a%3Cb%3E.png>");
    }

    #[test]
    fn destination_encodes_literal_percent_signs() {
        assert_eq!(destination("100%.png"), "100%25.png");
        assert_eq!(destination("a b%.png"), "<a b%25.png>");
    }

    #[test]
    fn alt_text_falls_back_when_the_name_has_nothing_usable() {
        assert_eq!(alt_text(""), "image");
        assert_eq!(alt_text("dir/---.png"), "image");
        assert_eq!(alt_text("[x].png"), "x");
    }

    #[test]
    fn path_selection_is_correct_after_multibyte_text() {
        let text = "été ";
        let (out, s) = from_path(text, (4, 4), "photo_été.png");
        assert_eq!(out, "été ![photo été](photo_été.png)");
        assert_eq!(picked(&out, s), "photo été");
    }
}
