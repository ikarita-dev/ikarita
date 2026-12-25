//! The comments of a Ruby file (29a, D595), from the tree of its parse.

use ikarita_model::{Comments, tokens};
use tree_sitter::Parser;

use crate::parse::repair;

/// True for a Ruby file by its name.
pub(crate) fn is_ruby(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    matches!(name, "Gemfile" | "Rakefile")
        || name
            .rsplit_once('.')
            .is_some_and(|(_, end)| matches!(end, "rb" | "rake" | "ru" | "gemspec"))
}

/// The comments and the tokens on more than one line; `None` when the file
/// does not parse.
pub(crate) fn comments(text: &str) -> Option<Comments> {
    if tokens::count(text.as_bytes()) > tokens::TOKENS {
        return None;
    }
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_ruby::LANGUAGE.into())
        .ok()?;
    let source = text;
    let (tree, repaired) = repair::parse(&mut parser, source)?;
    let text = repaired.as_ref().map_or(source, |own| own.text.as_str());
    let place = |at: usize| repaired.as_ref().map_or(at, |own| own.in_source(at));
    if tree.root_node().has_error() {
        return None;
    }
    let mut found = Comments::default();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let range = node.byte_range();
        if node.kind() == "comment" {
            if !is_directive(&text[range.clone()]) {
                found.comments.push(place(range.start)..place(range.end));
            }
        } else if node.child_count() == 0 && text[range.clone()].contains('\n') {
            found.solid.push(place(range.start)..place(range.end));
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

/// True for a magic comment, which Ruby or Sorbet reads, and for the `#!`
/// line.
fn is_directive(comment: &str) -> bool {
    if comment.starts_with("#!") {
        return true;
    }
    let text = comment.to_ascii_lowercase().replace('-', "_");
    [
        "frozen_string_literal:",
        "coding:",
        "coding=",
        "warn_indent:",
        "shareable_constant_value:",
        "typed:",
    ]
    .iter()
    .any(|word| text.contains(word))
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
    fn a_comment_goes_from_a_file_with_a_form_that_the_grammar_refuses() {
        let text = "def a = raise X, 1 # é one\ndef b(&)\n  c 1, & # two\nend\ndef d = raise Y # three\n# four\n";
        assert_eq!(
            rest(text).as_deref(),
            Some("def a = raise X, 1 \ndef b(&)\n  c 1, & \nend\ndef d = raise Y \n\n")
        );
    }

    #[test]
    fn a_comment_goes_and_a_magic_comment_stays() {
        let text = "# frozen_string_literal: true\n\n# An order.\nclass Order\n  A = \"# no #{1 + 1} comment\" # c\n  B = <<~T\n    # text\n\n    more\n  T\nend\n";
        assert_eq!(
            rest(text).as_deref(),
            Some(
                "# frozen_string_literal: true\n\n\nclass Order\n  A = \"# no #{1 + 1} comment\" \n  B = <<~T\n    # text\n\n    more\n  T\nend\n"
            )
        );
        let solid = comments(text).expect("a parse").solid;
        assert!(
            solid
                .iter()
                .any(|range| text[range.clone()].contains("text\n\n"))
        );
        assert_eq!(rest("class {"), None);
        assert_eq!(
            rest("=begin\nA doc.\n=end\nx = 1\n").as_deref(),
            Some("\nx = 1\n")
        );
    }
}
