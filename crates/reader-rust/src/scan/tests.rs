use super::*;

fn names(items: &[ModItem]) -> Vec<String> {
    items.iter().map(|item| item.name.clone()).collect()
}

#[test]
fn the_scan_finds_the_mod_items_of_a_file_that_does_not_parse() {
    let text = "//! Parser.\n\nmod tokens;\npub(crate) mod rules {\n    mod table;\n    fn broken() -> {}\n}\n#[cfg(test)]\nmod tests;\n#[path = \"other.rs\"]\npub mod r#extra;\nfn f() { let x = ; }\n";
    assert!(syn::parse_file(text).is_err());
    let items = mod_items(text).unwrap_or_default();
    assert_eq!(names(&items), ["tokens", "rules", "tests", "extra"]);
    let rules = &items[1];
    assert_eq!((rules.first_line, rules.mod_line), (4, 4));
    let body = rules
        .body
        .as_ref()
        .map(|body| (names(&body.items), body.last_line));
    assert_eq!(body, Some((vec!["table".to_owned()], 7)));
    assert!(items[2].attrs.test_module);
    assert_eq!((items[2].first_line, items[2].mod_line), (8, 9));
    assert_eq!(items[3].attrs.path.as_deref(), Some("other.rs"));
    assert!(items.iter().all(|item| item.outer_docs.is_empty()));
}

#[test]
fn the_scan_does_not_go_deeper_than_one_inline_module() {
    let text = "mod a { mod b { mod c; } }";
    let items = mod_items(text).unwrap_or_default();
    let b = items[0].body.as_ref().map(|body| &body.items[0]);
    assert_eq!(b.map(|b| b.name.as_str()), Some("b"));
    assert_eq!(
        b.and_then(|b| b.body.as_ref()).map(|body| body.items.len()),
        Some(0)
    );
}

#[test]
fn a_bracket_that_is_not_closed_gives_no_module() {
    assert!(mod_items("mod a;\nfn f() {\n").is_none());
}

#[test]
fn a_mod_inside_a_function_is_not_at_the_top_level() {
    let items = mod_items("fn f() { mod hidden; }\nmod seen;").unwrap_or_default();
    assert_eq!(names(&items), ["seen"]);
}

#[test]
fn a_file_with_too_many_tokens_is_scanned_with_all_its_tokens() {
    // The guard stops at its limit of tokens; the scan reads the tokens
    // that the guard read and the tokens after them, in their order.
    let many = "x?".repeat(guard::TOKENS / 2 + 10);
    let text = format!("mod a;\n{many}\nmod b {{ mod c; }}\n#[path = \"d.rs\"]\nmod d;\n");
    let (file, tree) = crate::source::parse_full(text.as_bytes());
    assert!(tree.is_none());
    assert!(file.syntax_error);
    assert_eq!(names(&file.items), ["a", "b", "d"]);
    assert_eq!(
        names(&file.items[1].body.as_ref().expect("a body").items),
        ["c"]
    );
    assert_eq!(file.items[2].attrs.path.as_deref(), Some("d.rs"));
}
