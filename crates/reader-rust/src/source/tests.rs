use super::*;
use syn::Item;

#[test]
fn a_parsed_file_gives_its_mod_items_with_their_lines() {
    let text = "//! Root.\n\n/// Panel.\n#[cfg(unix)]\npub mod panel {\n    //! Inside.\n    mod widgets {}\n}\nfn f() { mod hidden {} }\nimpl X { }\nmod r#type;\n";
    let file = parse(text.as_bytes());
    assert!(!file.syntax_error);
    assert_eq!(file.inner_docs.len(), 1);
    let names: Vec<&str> = file.items.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(names, ["panel", "type"]);
    let panel = &file.items[0];
    assert_eq!((panel.first_line, panel.mod_line), (3, 5));
    assert_eq!((panel.outer_docs.len(), panel.inner_docs.len()), (1, 1));
    assert_eq!(panel.attrs.path, None);
    let body = panel
        .body
        .as_ref()
        .map(|body| (body.items.len(), body.last_line));
    assert_eq!(body, Some((1, 8)));
    assert!(file.items[1].body.is_none());
}

#[test]
fn a_file_that_is_not_utf8_has_a_syntax_error_and_no_module() {
    let file = parse(b"mod a;\n\xff\xfe");
    assert!(file.syntax_error);
    assert!(file.items.is_empty());
}

#[test]
fn a_file_with_a_syntax_error_has_no_inner_attributes() {
    let file = parse(b"//! Doc.\nmod a;\nfn f( {}\n");
    assert!(file.syntax_error);
    assert!(file.inner_docs.is_empty());
}

#[test]
fn a_file_over_the_limit_is_not_parsed_and_not_scanned() {
    let mut text = "mod a;\n".repeat(10);
    text.push_str(&" ".repeat(LIMIT));
    let file = parse(text.as_bytes());
    assert!(file.syntax_error);
    assert!(file.items.is_empty());
}

#[test]
fn the_summaries_are_taken_only_for_the_patterns_of_the_crate() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/examples/rust-pattern-axum-route/repo/crates/api");
    let mut sources = Sources::new(root);
    sources.get("src/lib.rs");
    assert_eq!(sources.summed(), 0);
    sources.summarize(vec![&crate::patterns::worker_router::WorkerRouter]);
    sources.get("src/routes/mod.rs");
    sources.get("src/routes/admin.rs");
    assert_eq!(sources.summed(), 2);
    // The summaries are taken; a file parsed before is parsed again, for
    // the patterns of the crate.
    assert!(matches!(
        sources.take_summaries("src/routes/mod.rs"),
        Some(Origin::Summed(summaries)) if summaries.len() == 1
    ));
    assert!(matches!(
        sources.take_summaries("src/lib.rs"),
        Some(Origin::Summed(summaries)) if summaries.len() == 1
    ));
    assert_eq!(sources.summed(), 1);
    sources.summarize(Vec::new());
    assert_eq!(sources.summed(), 0);
    sources.get("src/routes/orders.rs");
    assert_eq!(sources.summed(), 0);
}

/// A function with `statements` statements `a;`: two tokens each.
fn statements(statements: usize) -> String {
    format!("pub fn f() {{ {}}}\n", "a; ".repeat(statements))
}

/// Where the first span of a fresh parse starts in the texts that
/// `proc_macro2` keeps for this thread.
fn first_span_start() -> usize {
    let (_, syntax) = parse_full(b"fn f() {}\n");
    let syntax = syntax.expect("the file parses");
    let Some(Item::Fn(function)) = syntax.items.first() else {
        panic!("a function");
    };
    let text = format!("{:?}", function.sig.fn_token.span);
    let start = text.trim_start_matches("bytes(");
    start[..start.find("..").expect("a range")]
        .parse()
        .expect("a number")
}

#[test]
fn the_texts_of_the_parsed_files_do_not_add_up() {
    // Each parse adds the text of the file to the source map of
    // `proc_macro2`; the reader forgets them after each file, as no
    // syntax tree stays alive (04b, "The memory of the reader").
    let text = statements(10_000);
    let mut sources = Sources::new(std::path::PathBuf::from("/nonexistent"));
    for path in ["src/a.rs", "src/b.rs", "src/c.rs"] {
        assert!(!sources.insert_text(path, &text).syntax_error);
    }
    assert!(first_span_start() < 100);
    // The patterns keep summaries, not trees: the texts go after each
    // file too.
    sources.summarize(crate::patterns::PATTERNS.to_vec());
    sources.insert_text("src/d.rs", &text);
    assert_eq!(sources.summed(), 1);
    assert!(first_span_start() < 100);
}
