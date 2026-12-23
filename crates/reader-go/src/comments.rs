//! The comments of a Go file (29a, D595), from the tree of its parse.

use ikarita_model::Comments;
use tree_sitter::Parser;

use crate::tokens;

/// The comments and the tokens on more than one line; `None` when the file
/// does not parse.
pub(crate) fn comments(text: &str) -> Option<Comments> {
    if tokens::count(text.as_bytes()) > tokens::TOKENS {
        return None;
    }
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_go::LANGUAGE.into()).ok()?;
    let tree = parser.parse(text, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let mut found = Comments::default();
    // With cgo, the comment above `import "C"` is C code: each comment of
    // the file counts.
    let cgo = text.contains("import \"C\"");
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let range = node.byte_range();
        if node.kind() == "comment" {
            if !cgo && !is_directive(&text[range.clone()]) {
                found.comments.push(range);
            }
        } else if node.child_count() == 0 && text[range.clone()].contains('\n') {
            found.solid.push(range);
        } else if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return Some(found);
            }
        }
    }
}

/// True for a comment that the Go tools read: `//go:build`, `//go:embed`,
/// `// +build`, `//export`, `//line`.
fn is_directive(comment: &str) -> bool {
    [
        "//go:",
        "// +build",
        "//+build",
        "//export ",
        "//line ",
        "/*line ",
    ]
    .iter()
    .any(|start| comment.starts_with(start))
}

#[cfg(test)]
mod tests {
    use super::comments;

    fn rest(text: &str) -> Option<String> {
        let found = comments(text)?;
        let mut out = text.to_owned();
        for range in found.comments.into_iter().rev() {
            out.replace_range(range, "");
        }
        Some(out)
    }

    #[test]
    fn a_comment_goes_and_a_directive_stays() {
        let text = "//go:build linux\n\n// Package a counts.\npackage a\n\n//go:embed x.txt\nvar b = `// no\n\ncomment` /* c */ + \"// d\" // e\n";
        assert_eq!(
            rest(text).as_deref(),
            Some(
                "//go:build linux\n\n\npackage a\n\n//go:embed x.txt\nvar b = `// no\n\ncomment`  + \"// d\" \n"
            )
        );
        let solid = comments(text).expect("a parse").solid;
        assert!(
            solid
                .iter()
                .any(|range| text[range.clone()].contains("no\n\ncomment"))
        );
        assert_eq!(rest("package a\nfunc {"), None);
        let cgo = "package a\n\n// #include <a.h>\nimport \"C\"\n";
        assert_eq!(rest(cgo).as_deref(), Some(cgo));
    }
}
