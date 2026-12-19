use ikarita_model::Place;

use super::{code_link, code_span, one_line, page_target, quote, yaml_string};

#[test]
fn a_code_span() {
    assert_eq!(code_span("shop-api"), "`shop-api`");
    assert_eq!(code_span("a`b"), "``a`b``");
    assert_eq!(code_span("a``b`"), "``` a``b` ```");
    assert_eq!(code_span("`x"), "`` `x ``");
    assert_eq!(code_span(" x"), "`  x `");
    assert_eq!(code_span("a\tb\u{7f}"), "`a\u{fffd}b\u{fffd}`");
    assert_eq!(code_span("::new:: *x* $y$ #12"), "`::new:: *x* $y$ #12`");
    assert_eq!(code_span("x "), "` x  `");
    assert_eq!(code_span("   "), "`   `");
    assert_eq!(code_span("a\nb"), "`a\u{fffd}b`");
    assert_eq!(code_span("Café é"), "`Café é`");
}

#[test]
fn a_yaml_string() {
    assert_eq!(
        yaml_string("Reads `a:b` and \"#x\" \\ y."),
        "\"Reads `a:b` and \\\"#x\\\" \\\\ y.\""
    );
    assert_eq!(yaml_string("a\tb"), "\"a\\u0009b\"");
    assert_eq!(
        yaml_string("\u{85}\u{2028}\u{2029}\u{feff}\u{fffe}\u{ffff}\u{1b}"),
        "\"\\u0085\\u2028\\u2029\\uFEFF\\uFFFE\\uFFFF\\u001B\""
    );
    assert_eq!(yaml_string("é: #"), "\"é: #\"");
}

#[test]
fn a_summary_on_one_line() {
    assert_eq!(one_line("a\nb\r\nc\rd"), "a b c d");
    assert_eq!(one_line("a\tb\t\tc"), "a b  c");
}

#[test]
fn the_links_to_a_page() {
    assert_eq!(
        page_target("crate/shop-api/routes/orders.md", "crate/shop-core.md"),
        "../../shop-core.md"
    );
    assert_eq!(
        page_target("crate/shop-api.md", "data-store/r2-shop-files.md"),
        "../data-store/r2-shop-files.md"
    );
    assert_eq!(
        page_target("crate/shop-api/routes/orders.md", "README.md"),
        "../../../README.md"
    );
    assert_eq!(
        page_target("crate/shop-api.md", "crate/shop-api/routes/orders.md"),
        "shop-api/routes/orders.md"
    );
    assert_eq!(
        page_target("README.md", "crate/shop-api.md"),
        "crate/shop-api.md"
    );
    assert_eq!(
        page_target(
            "crate/shop-api/routes/orders.md",
            "crate/shop-api/routes/products.md"
        ),
        "products.md"
    );
}

#[test]
fn the_links_to_the_code() {
    assert_eq!(
        code_link(
            "crate/shop-api.md",
            &Place::file("crates/shop-api/src/lib.rs")
        ),
        "[`crates/shop-api/src/lib.rs`](../../../crates/shop-api/src/lib.rs)"
    );
    assert_eq!(
        code_link("README.md", &Place::line("tools/sync/main.go", 3)),
        "[`tools/sync/main.go:3`](../../tools/sync/main.go#L3)"
    );
    assert_eq!(
        code_link("README.md", &Place::line("my tools/(a)#b%é.rs", 7)),
        "[`my tools/(a)#b%é.rs:7`](../../my%20tools/%28a%29%23b%25%C3%A9.rs#L7)"
    );
}

#[test]
fn the_quote_of_a_doc_comment() {
    let text = "# Title\n\nText.\n## Two\n###### Six\n####### Seven\n    # code\n#tag";
    assert_eq!(
        quote(text),
        [
            "> ### Title",
            ">",
            "> Text.",
            "> #### Two",
            "> ###### Six",
            "> ####### Seven",
            ">     # code",
            "> #tag",
        ]
    );
}

#[test]
fn the_headings_inside_a_fence_stay() {
    let text = "```rust\n# use x;\n```\n~~~~\n# a\n~~~\n# b\n~~~~ \n# c";
    assert_eq!(
        quote(text),
        [
            "> ```rust",
            "> # use x;",
            "> ```",
            "> ~~~~",
            "> # a",
            "> ~~~",
            "> # b",
            "> ~~~~",
            "> ### c",
        ]
    );
}

#[test]
fn a_fence_that_is_not_closed_is_closed() {
    assert_eq!(
        quote("Text.\n\n````go\nfunc a() {}"),
        ["> Text.", ">", "> ````go", "> func a() {}", "> ````"]
    );
    // A closing line needs at least as many of the same character.
    assert_eq!(
        quote("~~~~\n~~~\n```"),
        ["> ~~~~", "> ~~~", "> ```", "> ~~~~"]
    );
}

#[test]
fn a_tab_goes_to_the_next_stop_of_4() {
    assert_eq!(
        quote("\tfunc()\na\tb\nabcd\te"),
        [">     func()", "> a   b", "> abcd    e"]
    );
}

#[test]
fn other_markdown_stays_as_it_is() {
    let text = "Title\n=====\n\n<!-- not closed\n<pre>\n---";
    assert_eq!(
        quote(text),
        [
            "> Title",
            "> =====",
            ">",
            "> <!-- not closed",
            "> <pre>",
            "> ---"
        ]
    );
}

#[test]
fn a_backtick_fence_with_a_backtick_after_it_is_not_a_fence() {
    assert_eq!(quote("``` x ```\n# In"), ["> ``` x ```", "> ### In"]);
    // A tilde fence can have a backtick in its info string.
    assert_eq!(
        quote("~~~ x `y`\n# In\n~~~"),
        ["> ~~~ x `y`", "> # In", "> ~~~"]
    );
}

#[test]
fn an_empty_text_and_a_text_of_only_spaces() {
    assert_eq!(code_span(""), "(empty)");
    assert_eq!(code_span(" "), "` `");
    assert_eq!(code_span("   "), "`   `");
}
