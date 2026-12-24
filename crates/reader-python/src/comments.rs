use ikarita_model::{CodeParser as _, Comments, tokens};
use tree_sitter::Node;

use crate::parse::{PyParser, docstring, has_error};

/// The comments of a Python file and its tokens on more than one line (29a,
/// D595); `None` when the file does not parse. A docstring is a comment
/// too, except in a file that uses `__doc__` (32b, D619).
pub(crate) fn comments(text: &str) -> Option<Comments> {
    if tokens::count(text.as_bytes()) > tokens::TOKENS {
        return None;
    }
    let tree = PyParser::new().ok()?.tree(text)?;
    if has_error(&tree, text) {
        return None;
    }
    let uses_doc = names_doc(&tree, text);
    let block = script_block(text);
    let mut found = Comments::default();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let range = node.byte_range();
        if !uses_doc && matches!(node.kind(), "module" | "block") {
            found
                .comments
                .extend(docstring(node, text).map(|node| node.byte_range()));
        }
        if node.kind() == "comment" {
            if !is_directive(node, text) && !block.contains(&range.start) {
                found.comments.push(range);
            }
        } else if node.kind() == "pass_statement" && !uses_doc {
            if is_only_statement(node) {
                found.comments.push(range);
            }
        } else if node.kind() == "string" && text[range.clone()].contains('\n') {
            if !found.comments.contains(&range) {
                found.solid.push(range);
            }
        } else if node.kind() != "string" && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                found.comments.sort_by_key(|range| range.start);
                return Some(found);
            }
        }
    }
}

/// True for a `pass` that is the only statement of its body, or that stands
/// after a docstring only: it comes when the docstring goes.
fn is_only_statement(node: Node<'_>) -> bool {
    node.parent().is_some_and(|block| {
        let mut cursor = block.walk();
        block.kind() == "block"
            && block
                .named_children(&mut cursor)
                .filter(|child| child.kind() != "comment")
                .all(|child| {
                    child.id() == node.id()
                        || (child.kind() == "expression_statement"
                            && child
                                .named_child(0)
                                .is_some_and(|value| value.kind() == "string"))
                })
    })
}

/// True when the code names `__doc__`: it prints or reads its docstrings.
fn names_doc(tree: &tree_sitter::Tree, text: &str) -> bool {
    if !text.contains("__doc__") {
        return false;
    }
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.kind() == "identifier" && &text[node.byte_range()] == "__doc__" {
            return true;
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return false;
            }
        }
    }
}

/// The bytes of the block `# /// script` … `# ///`, which `uv` and `pipx`
/// read.
fn script_block(text: &str) -> std::ops::Range<usize> {
    let line = |mark: &str, from: usize| {
        text[from..]
            .match_indices(mark)
            .map(|(at, _)| from + at)
            .find(|at| {
                (*at == 0 || text.as_bytes()[at - 1] == b'\n')
                    && matches!(text.as_bytes().get(at + mark.len()), None | Some(b'\n'))
            })
    };
    match line("# /// script", 0) {
        Some(start) => {
            let end = line("# ///", start + 1).map_or(text.len(), |end| end + 5);
            start..end
        }
        None => 0..0,
    }
}

/// True for a comment that Python or a tool of the language reads: the
/// first line `#!`, the coding of the file, and the comments of types.
fn is_directive(node: Node<'_>, text: &str) -> bool {
    let comment = &text[node.byte_range()];
    let row = node.start_position().row;
    let words = comment.trim_start_matches('#').trim_start();
    (row == 0 && comment.starts_with("#!"))
        || (row < 2 && (words.contains("coding:") || words.contains("coding=")))
        || ["type:", "pyright:", "mypy:", "cython:", "pyre-", "pytype:"]
            .iter()
            .any(|tool| words.starts_with(tool))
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
        Some(
            out.lines()
                .map(str::trim_end)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }

    #[test]
    fn a_comment_and_a_docstring_go_and_the_code_stays() {
        let text = "\"\"\"Text.\"\"\"\n# c\nimport a  # d\nclass B:\n    '''One.'''\n    def f(self):\n        \"One.\"\n        return '# no'\nx = '''\n# t\n\n'''\n";
        assert_eq!(
            rest(text).as_deref(),
            Some("import a\nclass B:\n    def f(self):\n        return '# no'\nx = '''\n# t\n'''")
        );
        let solid = comments(text).expect("a parse").solid;
        assert_eq!(solid.len(), 1);
    }

    #[test]
    fn a_pass_in_the_place_of_a_docstring_is_no_change() {
        let before = rest("class A(E):\n    \"\"\"Closed.\"\"\"\n");
        assert_eq!(before, rest("class A(E):\n    pass\n"));
        assert_eq!(
            before,
            rest("class A(E):\n    \"\"\"Closed.\"\"\"\n    pass\n")
        );
        assert_ne!(rest("if a:\n    pass\n    b()\n"), rest("if a:\n    b()\n"));
    }

    #[test]
    fn a_file_that_reads_its_docstring_keeps_it() {
        let text = "\"\"\"Use: x.\"\"\"\nprint(__doc__)";
        assert_eq!(rest(text).as_deref(), Some(text));
        assert_eq!(
            rest("\"\"\"Names `__doc__`.\"\"\"\na()").as_deref(),
            Some("a()")
        );
    }

    #[test]
    fn a_comment_that_a_tool_reads_is_code() {
        for text in [
            "#!/usr/bin/env python\n# -*- coding: utf-8 -*-\na()",
            "a()  # type: ignore",
            "# /// script\n# dependencies = [\"a\"]\n# ///\na()",
        ] {
            assert_eq!(rest(text).as_deref(), Some(text));
        }
        assert_eq!(
            rest("a()  # noqa: E501\n# /// other\n").as_deref(),
            Some("a()")
        );
    }

    #[test]
    fn a_file_with_an_error_has_no_comments() {
        assert_eq!(rest("# a\nx = (\n"), None);
        assert_eq!(
            rest("lazy import a  # b\n").as_deref(),
            Some("lazy import a")
        );
    }
}
