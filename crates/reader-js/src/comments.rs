//! The comments of a TypeScript or JavaScript file and of a component file (29a, D595), from the tree of its parse.

use ikarita_model::Comments;
use tree_sitter::Tree;

use crate::component::{Flavor, mask};
use crate::parse::{Grammar, JsParser};
use ikarita_model::tokens;

/// The comments and the tokens on more than one line; `None` when the file
/// does not parse. In a component file, only the script blocks have
/// comments that go, and the HTML comment that is the first thing in the
/// file: each other byte of the markup and of the style counts.
pub(crate) fn comments(path: &str, text: &str) -> Option<Comments> {
    let Some(flavor) = Flavor::of(path) else {
        return of_text(Grammar::of_path(path), text);
    };
    let masked = mask(flavor, text);
    if masked.open {
        return None;
    }
    let mut found = of_text(masked.grammar, &masked.text)?;
    let mut at = 0;
    if masked.html_doc.is_some() {
        let start = text.find("<!--")?;
        let end = start + text[start..].find("-->")? + 3;
        found.comments.insert(0, start..end);
        at = end + (text[end..].len() - text[end..].trim_start().len());
    }
    for block in masked.blocks {
        if at < block.start {
            found.solid.push(at..block.start);
        }
        at = at.max(block.end);
    }
    if at < text.len() {
        found.solid.push(at..text.len());
    }
    Some(found)
}

fn of_text(grammar: Grammar, text: &str) -> Option<Comments> {
    if tokens::count(text.as_bytes()) > tokens::TOKENS {
        return None;
    }
    let tree = JsParser::new().ok()?.tree(grammar, text)?;
    (!tree.root_node().has_error()).then(|| of_tree(&tree, text))
}

fn of_tree(tree: &Tree, text: &str) -> Comments {
    let mut found = Comments::default();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let range = node.byte_range();
        if matches!(node.kind(), "comment" | "html_comment") {
            if !is_directive(&text[range.clone()]) {
                found.comments.push(range);
            }
        } else if node.child_count() == 0 && text[range.clone()].contains('\n') {
            found.solid.push(range);
        } else if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return found;
            }
        }
    }
}

/// True for a comment that a compiler or a bundler reads.
fn is_directive(comment: &str) -> bool {
    [
        "@ts-nocheck",
        "@ts-check",
        "@ts-ignore",
        "@ts-expect-error",
        "@jsx",
        "@flow",
        "@vite-ignore",
        "webpack",
        "turbopack",
        "__PURE__",
        "__NO_SIDE_EFFECTS__",
        "sourceMappingURL",
    ]
    .iter()
    .any(|word| comment.contains(word))
        || (comment.starts_with("///") && comment[3..].trim_start().starts_with('<'))
}

#[cfg(test)]
mod tests {
    use super::comments;

    fn rest(path: &str, text: &str) -> Option<String> {
        let found = comments(path, text)?;
        let mut out = text.to_owned();
        for range in found.comments.into_iter().rev() {
            out.replace_range(range, "");
        }
        Some(out)
    }

    #[test]
    fn a_comment_goes_and_an_instruction_stays() {
        let text = "/** @file A. */\n// @ts-nocheck\nconst a = `// no\n\n${1 /* c */}`; // d\nconst b = <p>// text</p>;\nconst r = /\\/\\/x/;\n";
        assert_eq!(
            rest("a.tsx", text).as_deref(),
            Some(
                "\n// @ts-nocheck\nconst a = `// no\n\n${1 }`; \nconst b = <p>// text</p>;\nconst r = /\\/\\/x/;\n"
            )
        );
        let solid = comments("a.tsx", text).expect("a parse").solid;
        assert!(
            solid
                .iter()
                .any(|range| text[range.clone()].contains("no\n\n"))
        );
        assert_eq!(rest("a.ts", "const = {"), None);
        assert_eq!(
            rest(
                "a.ts",
                "/// <reference types=\"x\" />\nimport(/* webpackChunkName: \"a\" */ \"./a\");\n"
            )
            .as_deref(),
            Some("/// <reference types=\"x\" />\nimport(/* webpackChunkName: \"a\" */ \"./a\");\n")
        );
    }

    #[test]
    fn in_a_component_file_only_the_script_and_the_first_comment() {
        let text = "<script setup>\n// The cart.\nconst a = 1;\n</script>\n\n<template>\n<!-- kept -->\n</template>\n";
        assert_eq!(
            rest("a/B.vue", text).as_deref(),
            Some(
                "<script setup>\n\nconst a = 1;\n</script>\n\n<template>\n<!-- kept -->\n</template>\n"
            )
        );
        let html = "<!-- The badge. -->\n\n<template><b/></template>\n";
        assert_eq!(
            rest("B.vue", html).as_deref(),
            Some("\n\n<template><b/></template>\n")
        );
        let astro = "---\n// The page.\nconst a = 1;\n---\n<p>{a}</p>\n";
        assert_eq!(
            rest("a.astro", astro).as_deref(),
            Some("---\n\nconst a = 1;\n---\n<p>{a}</p>\n")
        );
    }
}
