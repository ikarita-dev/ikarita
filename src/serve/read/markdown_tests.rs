//! The tests of the tree of a Markdown file (34a, "The tree"): its nodes,
//! its links, the HTML of a hostile file, and its limits.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::links::link;
use super::markdown::{is_markdown, tree};

fn made(text: &str) -> Value {
    let files: HashSet<String> = ["README.md", "docs/a b.md", "docs/spec/c.md", "src/a.rs"]
        .map(str::to_owned)
        .into();
    tree(text, |to| link("docs/spec/c.md", to, &files)).expect("a tree")
}

#[test]
fn the_nodes_of_a_document() {
    assert!(is_markdown("A.MD") && is_markdown("a.mdx") && is_markdown("a.markdown"));
    assert!(!is_markdown("a.md.txt"));
    assert_eq!(
        made("# A *b*\n\ntext `c`\\\nd ~~e~~\n\n1. f\n\n---\n"),
        json!([
            ["h1", { "name": "a-b" }, "A ", ["em", "b"]],
            ["p", "text ", ["code", "c"], ["br"], "d ", ["del", "e"]],
            ["ol", { "start": 1 }, ["li", "f"]],
            ["hr"]
        ])
    );
    assert_eq!(
        made("- [x] a\n- [ ] b\n"),
        json!([["ul",
            ["li", ["task", { "done": true }], "a"],
            ["li", ["task", { "done": false }], "b"]]])
    );
    assert_eq!(
        made("| a | b |\n|:-:|--:|\n| 1 | 2 |\n"),
        json!([["table",
            ["thead", ["tr", ["th", { "align": "center" }, "a"], ["th", { "align": "right" }, "b"]]],
            ["tr", ["td", { "align": "center" }, "1"], ["td", { "align": "right" }, "2"]]]])
    );
    assert_eq!(made("```js\na < b\n```\n"), json!([["pre", "a < b\n"]]));
    assert_eq!(
        made("> [!NOTE]\n> a\n"),
        json!([["blockquote", ["p", ["strong", "Note"]], ["p", "a"]]])
    );
    assert_eq!(
        made("a[^1]\n\n[^1]: b\n"),
        json!([["p", "a", ["sup", "1"]], ["note", ["sup", "1"], ["p", "b"]]])
    );
    // Two headings with one name, as on GitHub.
    let two = made("## Ä b!\n\n## Ä b\n");
    assert_eq!(
        (&two[0][1]["name"], &two[1][1]["name"]),
        (&"ä-b".into(), &"ä-b-1".into())
    );
}

#[test]
fn front_matter_is_one_node_and_can_give_the_title() {
    assert_eq!(
        made("---\ntitle: \"The map\"\ntype: Spec\n---\ntext\n"),
        json!([
            ["front", { "title": "The map" }, "title: \"The map\"\ntype: Spec"],
            ["h1", "The map"],
            ["p", "text"]
        ])
    );
    let own = made("---\ntitle: The map\n---\n# Own\n");
    assert_eq!(own[1], json!(["h1", { "name": "own" }, "Own"]));
    assert_eq!(own.as_array().map(Vec::len), Some(2));
    // Only at the start, and only with its end.
    assert_eq!(made("a\n\n---\n\nb: c\n\n---\n")[1], json!(["hr"]));
    assert_eq!(made("---\n\na\n")[0], json!(["hr"]));
}

#[test]
fn a_link_goes_to_three_schemes_or_to_a_file_of_the_list() {
    let to = |address: &str| made(&format!("[x](<{address}>)"))[0][1][1].clone();
    assert_eq!(
        to("https://a.example/?b#c"),
        json!({ "out": "https://a.example/?b#c" })
    );
    assert_eq!(to("HTTP://a.example"), json!({ "out": "HTTP://a.example" }));
    assert_eq!(
        to("mailto:a@b.example"),
        json!({ "out": "mailto:a@b.example" })
    );
    assert_eq!(
        to("../a%20b.md#c%20d"),
        json!({ "file": "docs/a b.md", "at": "c d" })
    );
    assert_eq!(
        to("../../src/a.rs#L3"),
        json!({ "file": "src/a.rs", "at": "L3" })
    );
    assert_eq!(to("#c"), json!({ "at": "c" }));
    // From the root, or from the folder of a bundle.
    assert_eq!(to("/README.md"), json!({ "file": "README.md" }));
    assert_eq!(to("/spec/c.md"), json!({ "file": "docs/spec/c.md" }));
    for address in [
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        " javascript:alert(1)",
        "java&#x09;script:alert(1)",
        "&#1;javascript:alert(1)",
        "&#106;avascript:alert(1)",
        "vbscript:a",
        "data:text/html,b",
        "file:///etc/passwd",
        "blob:a",
        "//evil.example/a",
        "\\\\\\\\evil.example",
        "/etc/passwd",
        "../../../outside.txt",
        "%2e%2e/%2e%2e/%2e%2e/outside.txt",
        "../a%00.md",
        "%ff",
        "not-there.md",
        "",
    ] {
        let value = to(address);
        assert!(value.get("lost").is_some(), "{address}: {value}");
        assert_eq!(value.as_object().map(serde_json::Map::len), Some(1));
    }
    assert_eq!(
        made("<javascript:alert(1)>")[0][1][1],
        json!({ "lost": "javascript:alert(1)" })
    );
}

/// The names of all nodes of the tree.
fn names(node: &Value, all: &mut HashSet<String>) {
    let Some(node) = node.as_array() else { return };
    let rest = match node.first() {
        Some(Value::String(name)) => {
            all.insert(name.clone());
            &node[1..]
        }
        _ => &node[..],
    };
    rest.iter().for_each(|node| names(node, all));
}

#[test]
fn html_is_only_ever_text() {
    assert_eq!(
        made("a <b onclick=\"x\">b</b><br><img src=x onerror=alert(1)> c"),
        json!([["p", "a b", ["br"], " c"]])
    );
    // A block with only images, tags and comments gives nothing.
    for text in [
        "<p align=\"center\">\n<a href=\"b\"><img src=\"c\" alt=\"d\"></a>\n</p>\n",
        "<!-- a\n\n<b>c</b> -->\n",
        "<script>\nalert('</a>')\n</script>\n",
        "<STYLE>a { b: c }</sTyle >\n",
        "<img src=x onerror=alert(1)> <br>\n",
        "<iframe srcdoc=\"<script>alert(1)</script>\"></iframe>\n",
    ] {
        assert_eq!(made(text), json!([]), "{text}");
    }
    assert_eq!(
        made(
            "<h1 align=\"center\">A &amp; b</h1>\n<p title=\"x > y\">c<br>d &lt;script&gt; 1 < 2</p>\n"
        ),
        json!([["h1", "A & b"], ["p", "c"], ["p", "d <script> 1 < 2"]])
    );
    let mut all = HashSet::new();
    names(
        &made("<svg onload=a>x</svg>\n\n<div>y</div>\n\n<h7>z</h7>\n\n![i](javascript:a)\n"),
        &mut all,
    );
    let known: HashSet<String> = ["p", "img"].map(str::to_owned).into();
    assert_eq!(all, known);
    assert_eq!(
        made("![a](https://b.example/c.png)")[0][1],
        json!(["img", { "address": "https://b.example/c.png" }, "a"])
    );
}

#[test]
fn a_hostile_document_ends_soon() {
    let files = HashSet::new();
    let deep = [
        ">".repeat(100),
        "- ".repeat(100) + "a",
        "*a _b ".repeat(100) + &"_ *".repeat(100),
    ];
    for text in &deep[..2] {
        let error = tree(text, |to| link("a.md", to, &files)).expect_err("too deep");
        assert!(error.contains("64 levels"));
    }
    let many = "*a* ".repeat(60_000);
    let error = tree(&many, |to| link("a.md", to, &files)).expect_err("too many");
    assert!(error.contains("50 000"));
    // Each of about 1 MB, in the debug build.
    let wide = format!(
        "{}|\n{}|\n{}",
        "|a".repeat(5_000),
        "|-".repeat(5_000),
        "|b\n".repeat(200_000)
    );
    for text in [
        &deep[2],
        &wide,
        &">".repeat(1_000_000),
        &"- ".repeat(500_000),
        &"[".repeat(1_000_000),
        &"![".repeat(500_000),
        &"[a](".repeat(250_000),
        &"<a".repeat(500_000),
        &"<!--".repeat(250_000),
        &"</script".repeat(125_000),
        &("<script>".to_owned() + &"</".repeat(500_000)),
        &("<p>".to_owned() + &"&".repeat(1_000_000)),
        &"`a``".repeat(250_000),
        &"*a**".repeat(250_000),
        &"[^a]: ".repeat(160_000),
        &"a\n".repeat(500_000),
    ] {
        let start = Instant::now();
        let _ = tree(text, |to| link("a.md", to, &files));
        let time = start.elapsed();
        assert!(time < Duration::from_secs(10), "{time:?}: {}", &text[..20]);
    }
}
