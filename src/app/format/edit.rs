//! Pure Markdown formatting transformations (no GTK here!)
//!
//! Every offset in this module is a *character* offset (Unicode scalar values), which is what
//! `gtk::TextIter::offset()` reports.

mod continuation;
mod heading;
mod inline;
mod line;
mod link;
mod list;
mod quote;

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
    Link,
}

impl FormatKind {
    pub const ALL: [Self; 10] = [
        Self::Bold,
        Self::Italic,
        Self::Strikethrough,
        Self::Code,
        Self::Heading,
        Self::Quote,
        Self::Bullets,
        Self::Numbered,
        Self::Tasks,
        Self::Link,
    ];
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
pub fn apply(kind: FormatKind, text: &str, selection: (usize, usize)) -> Edit {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let start = selection.0.min(selection.1).min(len);
    let end = selection.0.max(selection.1).min(len);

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
        FormatKind::Link => link::insert(&chars, start, end),
    }
}

/// What pressing Enter at `cursor` should do in a list item or block quote (continue it, or end it
/// when the item is empty), or `None` when Enter should behave normally
pub fn continue_line(text: &str, cursor: usize) -> Option<Edit> {
    let chars: Vec<char> = text.chars().collect();

    continuation::continue_line(&chars, cursor.min(chars.len()))
}

#[cfg(test)]
mod tests;
