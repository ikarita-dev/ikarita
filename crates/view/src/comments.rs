//! The comments of the style and the script stay in the source: each delivery of the page leaves them out (16a, D785).
//!
//! Only complete lines go: a line of a script that starts with `//`, and in
//! a style the lines from one that starts with `/*` to one that ends with
//! `*/`. Nothing else changes, so the text stays readable, with its names,
//! its indents and its lines. A comment after code on its line stays. The
//! tests compare each token of the source with the delivery, so a line in a
//! string or a template can never go.

/// A script without the lines that are only a comment.
pub(crate) fn script(text: &str) -> String {
    text.split_inclusive('\n')
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect()
}

/// A style without the comments that have their lines alone.
pub(crate) fn style(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut comment = String::new();
    for line in text.split_inclusive('\n') {
        if comment.is_empty() && !line.trim_start().starts_with("/*") {
            out.push_str(line);
            continue;
        }
        comment.push_str(line);
        if line.contains("*/") {
            // Code after the comment on its last line: the comment stays.
            if !line.trim_end().ends_with("*/") {
                out.push_str(&comment);
            }
            comment.clear();
        }
    }
    out + &comment
}

#[cfg(test)]
mod tests {
    use tree_sitter::{Node, Parser};

    use super::{script, style};
    use crate::{Mode, SCRIPT, STYLE, script as delivered, service, style as delivered_style};

    /// Each token of a script but the comments: its text. A string and a
    /// part of a template are one token each, so their lines count.
    fn tokens(text: &str) -> Vec<String> {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_javascript::LANGUAGE.into())
            .expect("the grammar");
        let tree = parser.parse(text, None).expect("a tree");
        assert!(!tree.root_node().has_error(), "a script that parses");
        let mut all = Vec::new();
        collect(tree.root_node(), text, &mut all);
        all
    }

    fn collect(node: Node<'_>, text: &str, all: &mut Vec<String>) {
        if node.kind() == "comment" {
            return;
        }
        let whole = matches!(node.kind(), "string" | "regex" | "template_string");
        if whole || node.child_count() == 0 {
            all.push(text[node.byte_range()].to_owned());
        }
        if !whole || node.kind() == "template_string" {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                collect(child, text, all);
            }
        }
    }

    /// The words of a style with no comment: no string of the style holds
    /// the start of a comment.
    fn words(text: &str) -> Vec<String> {
        let mut out = String::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once("/*") {
            assert_eq!(before.matches('"').count() % 2, 0, "not in a string");
            assert_eq!(before.matches('\'').count() % 2, 0, "not in a string");
            out.push_str(before);
            rest = after.split_once("*/").expect("the end of a comment").1;
        }
        out.push_str(rest);
        out.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn each_script_has_the_same_program_with_no_comment_line() {
        for (path, text) in SCRIPT {
            let source = crate::named(text, "0.1.0");
            assert_eq!(tokens(&source), tokens(&script(&source)), "{path}");
        }
        for mode in Mode::ALL {
            let source: String = SCRIPT
                .iter()
                .filter(|(path, _)| !mode.left_out().contains(path))
                .map(|(_, text)| *text)
                .collect();
            let source = format!("\"use strict\";\n(function () {{\n{source}}})();\n");
            let text = delivered("0.1.0", mode);
            assert_eq!(
                tokens(&crate::named(&source, "0.1.0")),
                tokens(&text),
                "{mode:?}"
            );
            assert!(
                text.lines()
                    .all(|line| !line.trim_start().starts_with("//"))
            );
        }
    }

    #[test]
    fn the_style_has_the_same_rules_with_no_comment() {
        let source = crate::named(STYLE.1, "0.1.0");
        let text = delivered_style("0.1.0");
        assert_eq!(words(&source), words(&text));
        assert!(!text.contains("/*"));
        let [_, _, (_, css), ..] = service::files("0.1.0");
        assert_eq!(css, text, "the view of the service has the same style");
    }

    #[test]
    fn only_a_complete_comment_line_goes() {
        assert_eq!(
            script("// a\nconst a = 'x // y'; // b\n  // c\nlet b;\n"),
            "const a = 'x // y'; // b\nlet b;\n"
        );
        assert_eq!(
            style("/* a\n   b */\n.c { d: e; } /* f */\n/* g */ .h {}\n/* i */\n"),
            ".c { d: e; } /* f */\n/* g */ .h {}\n"
        );
    }

    /// The tokens see a line that goes out of a template.
    #[test]
    fn the_test_finds_a_line_of_a_template_that_goes() {
        let text = "const a = `\n// b\n`;\n";
        assert_ne!(tokens(text), tokens(&script(text)));
    }
}
