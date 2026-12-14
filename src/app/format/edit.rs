//! Pure Markdown formatting transformations (no GTK here!)
//!
//! Every offset in this module is a *character* offset (Unicode scalar values), which is what
//! `gtk::TextIter::offset()` reports.

mod continuation;
mod heading;
mod image;
mod indent;
mod inline;
mod line;
mod link;
mod list;
mod quote;
mod table;

/// A formatting command available from the toolbar and keyboard shortcuts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatKind {
    Bold,
    Italic,
    Strikethrough,
    Code,
    Heading,
    Quote,
    Bullets,
    Numbered,
    Tasks,
    Outdent,
    Indent,
    Link,
    Image,
}

impl FormatKind {
    pub const ALL: [Self; 13] = [
        Self::Bold,
        Self::Italic,
        Self::Strikethrough,
        Self::Code,
        Self::Heading,
        Self::Quote,
        Self::Bullets,
        Self::Numbered,
        Self::Tasks,
        Self::Outdent,
        Self::Indent,
        Self::Link,
        Self::Image,
    ];
}

/// How one level of indentation is written: a number of spaces, or a tab character
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndentStyle {
    pub spaces: bool,
    pub width: usize,
}

impl Default for IndentStyle {
    fn default() -> Self {
        Self {
            spaces: true,
            width: 4,
        }
    }
}

impl IndentStyle {
    // The text that makes up one level of indentation
    fn unit(self) -> String {
        if self.spaces {
            " ".repeat(self.width)
        } else {
            "\t".to_owned()
        }
    }
}

/// One text replacement, plus the selection to restore once it has been applied
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// First character replaced
    pub start: usize,
    /// One past the last character replaced
    pub end: usize,
    pub replacement: String,
    /// `(from, to)` selection in the *resulting* text (equal values mean a plain cursor)
    pub selection: (usize, usize),
}

/// Compute the edit for `kind` given the document text and the current selection
pub fn apply(kind: FormatKind, text: &str, selection: (usize, usize), indent: IndentStyle) -> Edit {
    let chars: Vec<char> = text.chars().collect();
    let (start, end) = bounds(chars.len(), selection);

    match kind {
        FormatKind::Bold => inline::toggle(&chars, start, end, "**"),
        FormatKind::Italic => inline::toggle(&chars, start, end, "_"),
        FormatKind::Strikethrough => inline::toggle(&chars, start, end, "~~"),
        FormatKind::Code => inline::toggle(&chars, start, end, "`"),
        FormatKind::Heading => heading::cycle(&chars, start, end),
        FormatKind::Quote => quote::toggle(&chars, start, end),
        FormatKind::Bullets => list::toggle(&chars, start, end, list::Kind::Bullet),
        FormatKind::Numbered => list::toggle(&chars, start, end, list::Kind::Numbered),
        FormatKind::Tasks => list::toggle(&chars, start, end, list::Kind::Task),
        FormatKind::Outdent => indent::shift(&chars, start, end, indent, true),
        FormatKind::Indent => indent::shift(&chars, start, end, indent, false),
        FormatKind::Link => link::insert(&chars, start, end),
        FormatKind::Image => image::insert_address(&chars, start, end),
    }
}

/// Insert a Markdown table, with `rows` data rows and `columns` columns. The first header
/// placeholder is selected so the user can immediately replace it
pub(super) fn insert_table(
    text: &str,
    selection: (usize, usize),
    rows: usize,
    columns: usize,
) -> Edit {
    let chars: Vec<char> = text.chars().collect();
    let (start, end) = bounds(chars.len(), selection);

    table::insert(&chars, start, end, rows, columns)
}

/// Insert an image from a file path: `![alt](path)`, with the alt text selected for editing
pub fn image_from_path(text: &str, selection: (usize, usize), path: &str) -> Edit {
    let chars: Vec<char> = text.chars().collect();
    let (start, end) = bounds(chars.len(), selection);

    image::insert_path(&chars, start, end, path)
}

// An ordered selection, kept within a text of `len` characters
fn bounds(len: usize, selection: (usize, usize)) -> (usize, usize) {
    (
        selection.0.min(selection.1).min(len),
        selection.0.max(selection.1).min(len),
    )
}

/// What pressing Enter at `cursor` should do in a list item or block quote (continue it, or end it
/// when the item is empty), or `None` when Enter should behave normally
pub fn continue_line(text: &str, cursor: usize) -> Option<Edit> {
    let chars: Vec<char> = text.chars().collect();

    continuation::continue_line(&chars, cursor.min(chars.len()))
}

#[cfg(test)]
mod tests;
