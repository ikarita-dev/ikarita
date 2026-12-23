use ikarita_model::{Comments, tokens};

use crate::parse::{PhpParser, has_error};

/// The comments of a PHP file and its tokens on more than one line (29a,
/// D595; 31b, D564); `None` when the file does not parse. An attribute
/// (`#[…]`) is a node of its own, so it is never a comment, and the HTML
/// around the code is text of the app.
pub(crate) fn comments(text: &str) -> Option<Comments> {
    if tokens::count(text.as_bytes()) > tokens::TOKENS {
        return None;
    }
    let tree = PhpParser::new().ok()?.tree(text)?;
    if has_error(&tree, text) {
        return None;
    }
    let mut found = Comments::default();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let range = node.byte_range();
        if node.kind() == "comment" {
            if !is_directive(&text[range.clone()]) {
                found.comments.push(range);
            }
        } else if (node.child_count() == 0 || is_text(node.kind()))
            && text[range.clone()].contains('\n')
        {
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

/// The texts of PHP that have nodes inside them.
fn is_text(kind: &str) -> bool {
    matches!(
        kind,
        "string" | "encapsed_string" | "heredoc" | "nowdoc" | "shell_command_expression"
    )
}

/// True for a comment that a tool reads as code: an annotation of Doctrine
/// or Symfony from before the attributes of PHP 8 (`@ORM\Column(…)`,
/// `@Route(…)`: a tag with a capital letter), and the header of a WordPress
/// plugin, theme or template.
fn is_directive(comment: &str) -> bool {
    comment.lines().any(|line| {
        let line = line.trim_start_matches([' ', '\t', '/', '*', '#']);
        let annotation = line
            .strip_prefix('@')
            .is_some_and(|tag| tag.starts_with(|c: char| c.is_ascii_uppercase()));
        annotation
            || ["Plugin Name:", "Theme Name:", "Template Name:"]
                .iter()
                .any(|header| line.starts_with(header))
    })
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
    fn a_comment_goes_and_the_code_stays() {
        let text = "<h1>// text <!-- a --></h1>\n<?php\ndeclare(strict_types=1);\n/** An order. */\n#[Table('orders')] # c\nclass Order { // d\n  const A = '# no'; /* e */\n  const B = <<<X\n  // text\n\n  X;\n}\n";
        assert_eq!(
            rest(text).as_deref(),
            Some(
                "<h1>// text <!-- a --></h1>\n<?php\ndeclare(strict_types=1);\n\n#[Table('orders')] \nclass Order { \n  const A = '# no'; \n  const B = <<<X\n  // text\n\n  X;\n}\n"
            )
        );
        let solid = comments(text).expect("a parse").solid;
        assert!(
            solid
                .iter()
                .any(|range| text[range.clone()].contains("text\n\n"))
        );
    }

    #[test]
    fn a_comment_that_a_tool_reads_is_code() {
        for text in [
            "<?php\n/**\n * @ORM\\Entity\n */\nclass A {}\n",
            "<?php\n/** @Route(\"/a\") */\nfunction a() {}\n",
            "<?php\n/*\nPlugin Name: Shop\n*/\n",
        ] {
            assert_eq!(rest(text).as_deref(), Some(text));
        }
        assert_eq!(
            rest("<?php\n/** @var int */\n").as_deref(),
            Some("<?php\n\n")
        );
    }

    #[test]
    fn a_file_with_an_error_has_no_comments() {
        assert_eq!(rest("<?php\n// a\n$x = ;\n"), None);
        assert_eq!(
            rest("<?php\nf(list: $a); // b\n").as_deref(),
            Some("<?php\nf(list: $a); \n")
        );
    }
}
