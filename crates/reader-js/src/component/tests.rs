use super::{Flavor, Top, mask, scan, top_of};
use crate::parse::Grammar;

/// The content of each block of a file.
fn blocks(flavor: Flavor, text: &str) -> Vec<&str> {
    scan(flavor, text)
        .blocks
        .iter()
        .map(|block| &text[block.content.clone()])
        .collect()
}

#[test]
fn vue_root_scripts_and_a_template_with_nested_templates() {
    let text = "<template>\n  <template v-if=\"a\"><p>x</p></template>\n  <div>\"<script>no()</script>\"</div>\n</template>\n<script>\nexport default {};\n</script>\n<script setup lang=\"ts\">\nimport A from \"./A.vue\";\n</script>\n<style>a > b {}</style>\n";
    assert_eq!(
        blocks(Flavor::Vue, text),
        ["\nexport default {};\n", "\nimport A from \"./A.vue\";\n"]
    );
    let found = scan(Flavor::Vue, text);
    assert_eq!(found.blocks[1].lang.as_deref(), Some("ts"));
    assert!(found.blocks.iter().all(|block| !block.open));
}

#[test]
fn vue_custom_blocks_and_pug_are_raw_text() {
    let text = "<i18n>{ \"a\": \"<script>x</script>\" }</i18n>\n<template lang=\"pug\">\ndiv\n  template(v-if=\"a\") <template>\n</template>\n<docs><script>no</script></docs>\n<script>a()</script>";
    // The custom block ends at its first `</i18n>`, so the `<script>` of
    // the string is text; Pug ends at the first `</template>`.
    assert_eq!(blocks(Flavor::Vue, text), ["a()"]);
}

#[test]
fn a_closing_template_in_a_text_ends_the_template_early() {
    // A known limit, by design (25a): the scanner then reads the rest.
    let text = "<template><p>&lt;/template&gt; is fine, </template> is not</p></template>\n<script>b()</script>";
    assert_eq!(blocks(Flavor::Vue, text), ["b()"]);
}

#[test]
fn comments_hold_no_script() {
    let text = "<!-- <script>no()</script> -->\n<script>yes()</script>";
    assert_eq!(blocks(Flavor::Vue, text), ["yes()"]);
    assert_eq!(blocks(Flavor::Svelte, text), ["yes()"]);
    let astro = "---\n---\n<!-- <script>no()</script> --><div><script>yes()</script></div>";
    assert_eq!(blocks(Flavor::Astro, astro), ["", "yes()"]);
}

#[test]
fn svelte_module_and_instance_scripts_and_nested_scripts() {
    let text = "<script context=\"module\">export const a = 1;</script>\n<svelte:head><script>window.x = 1;</script></svelte:head>\n<script lang=\"ts\">let b = 2;</script>\n<button on:click={() => b > 1}>x</button>\n<br>\n<input value={a}>\n<Foo />\n<script module>c()</script>";
    assert_eq!(
        blocks(Flavor::Svelte, text),
        ["export const a = 1;", "let b = 2;", "c()"]
    );
}

#[test]
fn svelte_an_element_with_no_end_holds_nothing() {
    let text = "<div><p>open\n<script>a()</script>";
    assert_eq!(blocks(Flavor::Svelte, text), ["a()"]);
    let less = "<script>a()</script>\n{#if a<b}<p>x</p>{/if}\n<p>y</p>";
    assert_eq!(blocks(Flavor::Svelte, less), ["a()"]);
}

#[test]
fn astro_fence_with_a_byte_order_mark_empty_lines_and_spaces() {
    let text = "\u{feff}\n  \n---  \nimport A from \"./A.astro\";\n--- \n<A />";
    assert_eq!(
        blocks(Flavor::Astro, text),
        ["import A from \"./A.astro\";\n"]
    );
    assert!(blocks(Flavor::Astro, "<p>---</p>\n---\na\n---").is_empty());
    let open = scan(Flavor::Astro, "---\nimport A from \"./A\";\n<A />");
    assert!(open.blocks[0].open);
}

#[test]
fn the_type_and_the_src_of_a_script() {
    let text = "<script type=\"application/ld+json\">{\"a\":1}</script><script type=\"module\">m()</script><script type=\"text/typescript\">t()</script><script src=\"/x.js\"></script>";
    assert_eq!(blocks(Flavor::Astro, text), ["m()", "t()"]);
    let vue = "<script src=\"./cart.ts\"></script>\n<template><a/></template>";
    let found = scan(Flavor::Vue, vue);
    assert!(found.blocks.is_empty());
    assert_eq!(found.sources, [("./cart.ts".to_owned(), 0)]);
}

#[test]
fn a_block_with_no_end_runs_to_the_end_of_the_file() {
    let found = scan(
        Flavor::Vue,
        "<template><a/></template>\n<script>\nimport A from \"./A\";\n",
    );
    assert!(found.blocks[0].open);
    let masked = mask(
        Flavor::Vue,
        "<template><a/></template>\n<script>\nimport A from \"./A\";\n",
    );
    assert!(masked.open);
}

#[test]
fn the_masked_text_keeps_the_bytes_and_the_line_breaks() {
    let text = "<template>\r\n  <p>é ü 日本</p>\r\n</template>\r\n<script setup lang=\"ts\">\r\nimport A from \"./A.vue\";\r\n</script>\r\n";
    let masked = mask(Flavor::Vue, text);
    assert_eq!(masked.text.len(), text.len());
    assert_eq!(masked.grammar, Grammar::TypeScript);
    for (a, b) in masked.text.bytes().zip(text.bytes()) {
        if a != b {
            assert_eq!(a, b' ');
            assert!(b != b'\n' && b != b'\r');
        }
    }
    let line = masked
        .text
        .lines()
        .position(|line| line.contains("import"))
        .unwrap();
    assert_eq!(line, 4);
}

#[test]
fn the_grammar_of_the_blocks() {
    let one = |text: &str| mask(Flavor::Vue, text).grammar;
    assert_eq!(one("<script>a</script>"), Grammar::JavaScript);
    assert_eq!(one("<script lang=\"js\">a</script>"), Grammar::JavaScript);
    assert_eq!(one("<script lang=\"jsx\">a</script>"), Grammar::JavaScript);
    assert_eq!(
        one("<script lang=\"typescript\">a</script>"),
        Grammar::TypeScript
    );
    assert_eq!(one("<script lang=\"tsx\">a</script>"), Grammar::Tsx);
    assert_eq!(
        mask(
            Flavor::Svelte,
            "<script>a</script><script lang=\"ts\">b</script>"
        )
        .grammar,
        Grammar::TypeScript
    );
    assert_eq!(
        mask(Flavor::Astro, "---\na\n---").grammar,
        Grammar::TypeScript
    );
    let coffee = mask(
        Flavor::Vue,
        "<template><a/></template>\n<script lang=\"coffee\">a = 1</script>",
    );
    assert_eq!(coffee.unread, Some(2));
    assert!(!coffee.text.contains('a'));
}

#[test]
fn the_html_comment_at_the_top() {
    let doc = mask(
        Flavor::Vue,
        "\u{feff}\n<!--\n  A small round count\n  on an icon.\n-->\n<template><b/></template>",
    )
    .html_doc
    .unwrap();
    assert_eq!(doc.text, "A small round count\non an icon.");
    assert_eq!((doc.first_line, doc.last_line), (3, 4));
    assert!(
        mask(Flavor::Vue, "<!-- eslint-disable -->\n<template/>")
            .html_doc
            .is_none()
    );
    assert!(
        mask(Flavor::Vue, "<template/>\n<!-- late -->")
            .html_doc
            .is_none()
    );
}

#[test]
fn the_top_of_each_kind_of_file() {
    assert_eq!(
        top_of(
            "a/B.vue",
            "<template>\n<a/>\n</template>\n<script\n  setup>\n</script>"
        ),
        Some(Top::Block { line: 5 })
    );
    assert_eq!(
        top_of("B.vue", "<template><a/></template>"),
        Some(Top::Html)
    );
    assert_eq!(
        top_of("B.svelte", "<script lang=\"coffee\">a</script>"),
        Some(Top::Html)
    );
    assert_eq!(
        top_of("B.astro", "\n---\n---\n<p/>"),
        Some(Top::Block { line: 2 })
    );
    assert_eq!(
        top_of("B.astro", "<p/><script>a()</script>"),
        Some(Top::Fence)
    );
    assert_eq!(top_of("B.ts", "a"), None);
}

#[test]
fn any_text_keeps_its_length_and_its_line_breaks() {
    // A property test with a fixed seed: pieces of markup in any order.
    const PIECES: [&str; 24] = [
        "<script>",
        "</script>",
        "<script lang=\"ts\">",
        "<template>",
        "</template>",
        "<!--",
        "-->",
        "---\n",
        "\n",
        "\r\n",
        "<",
        ">",
        "/>",
        "{",
        "}",
        "\"",
        "'",
        "é",
        "日本",
        "<div a={() => b > c}>",
        "</div>",
        "import a from \"./a\";",
        " ",
        "<style>",
    ];
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    for _ in 0..3_000 {
        let mut text = String::new();
        for _ in 0..(seed % 40) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            text.push_str(PIECES[usize::try_from(seed % 24).unwrap()]);
        }
        for flavor in [Flavor::Vue, Flavor::Svelte, Flavor::Astro] {
            let masked = mask(flavor, &text);
            assert_eq!(masked.text.len(), text.len(), "{text:?}");
            for (a, b) in masked.text.bytes().zip(text.bytes()) {
                assert!(
                    a == b || (a == b' ' && b != b'\n' && b != b'\r'),
                    "{text:?}"
                );
            }
        }
    }
}

#[test]
fn the_scan_stays_linear_on_elements_with_no_end() {
    let text = format!("{}<script>a()</script>", "<div>".repeat(200_000));
    let start = std::time::Instant::now();
    assert_eq!(blocks(Flavor::Svelte, &text), ["a()"]);
    assert!(start.elapsed().as_secs() < 2);
}
