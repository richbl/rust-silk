//! Heading transformations

use super::{
    Edit,
    line::{block, collect, indent_len, shift_cursor},
};

/// Cycle the heading level of the first selected line: plain -> H1 -> H2 -> H3 -> plain
pub(super) fn cycle(chars: &[char], start: usize, end: usize) -> Edit {
    let (block_start, _, lines) = block(chars, start, start);
    let line = lines[0];
    let indent = indent_len(line);
    let rest = &line[indent..];

    let hashes = rest.iter().take_while(|c| **c == '#').count();
    let is_heading = (1..=6).contains(&hashes) && matches!(rest.get(hashes), None | Some(' '));
    let (level, old_prefix) = if is_heading {
        (
            hashes,
            indent + hashes + usize::from(rest.get(hashes) == Some(&' ')),
        )
    } else {
        (0, indent)
    };

    let next = match level {
        0 => 1,
        1..=5 => level + 1,
        _ => 0,
    };
    let new_marker = if next > 0 {
        format!("{} ", "#".repeat(next))
    } else {
        String::new()
    };

    let replacement = format!(
        "{}{}{}",
        collect(&line[..indent]),
        new_marker,
        collect(&line[old_prefix..])
    );
    let selection = if start == end {
        let col = shift_cursor(start - block_start, old_prefix, indent + new_marker.len());
        (block_start + col, block_start + col)
    } else {
        (block_start, block_start + replacement.chars().count())
    };

    Edit {
        start: block_start,
        end: block_start + line.len(),
        replacement,
        selection,
    }
}
#[cfg(test)]
mod tests {

    use crate::app::FormatKind;
    use crate::app::format::edit::tests::{picked, run};

    #[test]
    fn heading_cycles_through_three_levels_and_back_to_plain() {
        let mut text = "Title".to_owned();
        let mut seen = Vec::new();

        for _ in 0..6 {
            let (out, _) = run(FormatKind::Heading, &text, (2, 2));
            seen.push(out.clone());
            text = out;
        }

        assert_eq!(
            seen,
            [
                "# Title",
                "## Title",
                "### Title",
                "#### Title",
                "##### Title",
                "###### Title",
            ]
        );
    }

    #[test]
    fn heading_keeps_the_cursor_on_the_same_text() {
        let (out, s) = run(FormatKind::Heading, "Title", (2, 2));
        assert_eq!(out, "# Title");
        assert_eq!(s, (4, 4)); // Still after "Ti"

        let (out, s) = run(FormatKind::Heading, &out, s);
        assert_eq!(out, "## Title");
        assert_eq!(s, (5, 5));
    }

    #[test]
    fn heading_only_changes_the_first_selected_line() {
        let text = "one\ntwo";
        let (out, s) = run(FormatKind::Heading, text, (0, text.chars().count()));
        assert_eq!(out, "# one\ntwo");
        assert_eq!(picked(&out, s), "# one");
    }

    #[test]
    fn heading_deeper_than_three_returns_to_plain() {
        let (out, _) = run(FormatKind::Heading, "###### Deep", (0, 0));
        assert_eq!(out, "Deep");
    }

    #[test]
    fn heading_ignores_hashes_that_are_not_headings() {
        let (out, _) = run(FormatKind::Heading, "#hashtag", (0, 0));
        assert_eq!(out, "# #hashtag");
    }

    #[test]
    fn heading_on_a_blank_line_starts_a_heading() {
        let (out, s) = run(FormatKind::Heading, "", (0, 0));
        assert_eq!(out, "# ");
        assert_eq!(s, (2, 2));
    }

    #[test]
    fn heading_works_on_multibyte_text() {
        let (out, s) = run(FormatKind::Heading, "intro\nété", (8, 8));
        assert_eq!(out, "intro\n# été");
        assert_eq!(s, (10, 10));
    }
}
