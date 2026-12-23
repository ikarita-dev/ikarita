//! The text of the code of a file for its hash (29a, "The hash of the code"; D595): the text without its comments, without the empty lines and without the spaces at the end of a line. So a comment that comes or goes, with the empty lines around it, gives the same text.

use std::ops::Range;

use ikarita_model::Comments;

/// The comments of files, from the parse of the readers. The core asks for
/// all files of one map at once.
pub trait CommentReader {
    /// One item for each path, in the same order; `None` for a file with no
    /// reader, or that does not parse: its hash is the hash of its bytes.
    fn comments(&self, paths: &[String]) -> Vec<Option<Comments>>;
}

/// No reader: the hash of each file is the hash of its bytes.
pub struct NoComments;

impl CommentReader for NoComments {
    fn comments(&self, paths: &[String]) -> Vec<Option<Comments>> {
        paths.iter().map(|_| None).collect()
    }
}

/// The code of the lines `lines` (a range of bytes) of a text; `None` for
/// ranges that are not ranges of the text.
pub(crate) fn code_text(text: &str, part: Range<usize>, found: &Comments) -> Option<String> {
    let inside = |range: &&Range<usize>| range.end > part.start && range.start < part.end;
    let mut out = String::with_capacity(part.len());
    // The positions in `out` of the line breaks that count: those inside a
    // token on more than one line.
    let mut kept_breaks = Vec::new();
    let mut solid = found.solid.iter().filter(inside).peekable();
    let mut push = |out: &mut String, from: usize, to: usize| -> Option<()> {
        for (at, byte) in text.get(from..to)?.bytes().enumerate() {
            if byte != b'\n' {
                continue;
            }
            let at = from + at;
            while solid.next_if(|range| range.end <= at).is_some() {}
            if solid.peek().is_some_and(|range| range.start <= at) {
                kept_breaks.push(out.len() + at - from);
            }
        }
        out.push_str(text.get(from..to)?);
        Some(())
    };
    let mut at = part.start;
    for comment in found.comments.iter().filter(inside) {
        let start = comment.start.max(at);
        push(&mut out, at, start)?;
        at = comment.end.clamp(start, part.end);
        // `a /* b */ c` and `a c` are one code.
        let open = out.is_empty() || out.ends_with([' ', '\t', '\n']);
        if open && text.get(at..part.end)?.starts_with([' ', '\t']) {
            at += 1;
        }
    }
    push(&mut out, at, part.end)?;
    Some(without_empty_lines(&out, &kept_breaks))
}

/// The text without its empty lines and the spaces at the end of its
/// lines, but not at the line breaks at `kept`.
fn without_empty_lines(text: &str, kept: &[usize]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut start = 0;
    let mut kept_before = false;
    while start < text.len() {
        let end = text[start..].find('\n').map_or(text.len(), |at| start + at);
        let kept_after = kept.binary_search(&end).is_ok();
        let line = &text[start..end];
        let shown = if kept_after { line } else { line.trim_end() };
        if kept_before || kept_after || !shown.is_empty() {
            out.push_str(shown);
            out.push('\n');
        }
        kept_before = kept_after;
        start = end + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use ikarita_model::Comments;

    use super::code_text;

    /// The code of a text whose comments are between `«` and `»` and whose
    /// tokens on more than one line are between `‹` and `›`.
    fn code(marked: &str) -> String {
        let mut text = String::new();
        let mut found = Comments::default();
        let mut open = 0;
        for c in marked.chars() {
            match c {
                '«' | '‹' => open = text.len(),
                '»' => found.comments.push(open..text.len()),
                '›' => found.solid.push(open..text.len()),
                c => text.push(c),
            }
        }
        code_text(&text, 0..text.len(), &found).expect("good ranges")
    }

    #[test]
    fn a_comment_that_goes_leaves_nothing() {
        let bare = "use a;\n\nfn b() {\n    c(d, e);\n}\n";
        assert_eq!(code(bare), "use a;\nfn b() {\n    c(d, e);\n}\n");
        for with in [
            "«//! A header.»\n«//! More.»\n\nuse a;\n\nfn b() {\n    c(d, e);\n}\n",
            "«/** A\n * header. */»\n\n\nuse a;\nfn b() {\n    c(d, e);\n}",
            "use a; «// x»\n«// y»\nfn b() { \n\n    «/* z */»\n    c(d, «/* q */» e);\n}\n«// end»",
            "use a;\nfn b() {\n    «/* z */» c(d, e);\n}\n",
        ] {
            assert_eq!(code(with), code(bare), "{with}");
        }
        assert_ne!(code("use a;\nfn b() {\n    c(d, f);\n}\n"), code(bare));
    }

    #[test]
    fn each_byte_of_a_string_counts() {
        let text = "a = ‹\"one  \n\n// two\"›;\n\n";
        assert_eq!(code(text), "a = \"one  \n\n// two\";\n");
        assert_ne!(code(text), code("a = ‹\"one  \n// two\"›;\n"));
        assert_ne!(code(text), code("a = ‹\"one\n\n// two\"›;\n"));
    }

    #[test]
    fn a_wrong_range_gives_no_code() {
        let found = Comments {
            comments: std::iter::once(1..90).collect(),
            solid: Vec::new(),
        };
        assert!(code_text("é x", 0..4, &found).is_none());
    }
}
