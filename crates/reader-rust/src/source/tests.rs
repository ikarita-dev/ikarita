use super::*;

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
fn a_syntax_tree_is_kept_only_while_the_reader_asks_for_it() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/examples/rust-pattern-axum-route/repo/crates/api");
    let mut sources = Sources::new(root);
    sources.get("src/lib.rs");
    assert_eq!(sources.kept(), 0);
    sources.keep_syntax(true);
    sources.get("src/routes/mod.rs");
    sources.get("src/routes/admin.rs");
    assert_eq!(sources.kept(), 2);
    // A kept tree is taken; a file parsed before is parsed again.
    assert!(sources.take_syntax("src/routes/mod.rs").is_some());
    assert!(sources.take_syntax("src/lib.rs").is_some());
    assert_eq!(sources.kept(), 1);
    sources.keep_syntax(false);
    assert_eq!(sources.kept(), 0);
    sources.get("src/routes/orders.rs");
    assert_eq!(sources.kept(), 0);
}

/// A function with `statements` statements `a;`: two tokens each.
fn statements(statements: usize) -> String {
    format!("pub fn f() {{ {}}}\n", "a; ".repeat(statements))
}

#[test]
fn the_kept_syntax_trees_of_a_crate_stay_within_the_budget() {
    // Three files of more than half the budget each: the reader keeps the
    // tree of the first one only, so that the memory of the patterns
    // depends on the largest file and not on the sum of the files (04b).
    let text = statements(KEEP / 4 + 100);
    let mut sources = Sources::new(std::path::PathBuf::from("/nonexistent"));
    sources.keep_syntax(true);
    for path in ["src/a.rs", "src/b.rs", "src/c.rs"] {
        let file = sources.insert_text(path, &text);
        assert!(!file.syntax_error);
        assert!(file.tokens > KEEP / 2);
    }
    assert_eq!(sources.kept(), 1);
    assert!(sources.kept_tokens <= KEEP);
    assert!(matches!(
        sources.take_syntax("src/a.rs"),
        Some(Origin::Kept(_))
    ));
    // A file past the budget is parsed again from its file.
    assert!(matches!(
        sources.take_syntax("src/b.rs"),
        Some(Origin::Disk(_))
    ));
    // Small files are all kept.
    sources.keep_syntax(true);
    let small = statements(10);
    for path in ["src/d.rs", "src/e.rs", "src/f.rs"] {
        sources.insert_text(path, &small);
    }
    assert_eq!(sources.kept(), 3);
}
