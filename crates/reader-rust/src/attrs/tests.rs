use std::str::FromStr;

use proc_macro2::TokenStream;

use super::*;

fn condition(text: &str) -> bool {
    needs_test(TokenStream::from_str(text).unwrap_or_default())
}

fn module_attrs(source: &str) -> Vec<Attribute> {
    let file = syn::parse_file(source).unwrap();
    match file.items.into_iter().next() {
        Some(syn::Item::Mod(item)) => item.attrs,
        _ => panic!("no module in the source"),
    }
}

#[test]
fn a_condition_needs_test_by_the_rules_of_04b() {
    assert!(condition("test"));
    assert!(condition("all(test, unix)"));
    assert!(condition("all(unix, all(test))"));
    assert!(condition("any(test, all(test, unix))"));
    assert!(!condition("any(test, feature = \"x\")"));
    assert!(!condition("not(test)"));
    assert!(!condition("unix"));
    assert!(!condition("feature = \"test\""));
    assert!(!condition("all(unix, windows)"));
    assert!(condition("all(test,)"));
}

#[test]
fn a_test_item_has_cfg_test_or_an_attribute_test() {
    assert!(is_test_item(&module_attrs("#[cfg(test)] mod a;")));
    assert!(is_test_item(&module_attrs("#[tokio::test] mod a;")));
    assert!(is_test_item(&module_attrs("#[test] mod a;")));
    assert!(!is_test_item(&module_attrs("#[cfg(not(test))] mod a;")));
    assert!(!is_test_item(&module_attrs("#[testing] mod a;")));
    assert!(!is_test_item(&module_attrs(
        "#[cfg_attr(test, path = \"x.rs\")] mod a;"
    )));
}

#[test]
fn the_path_attribute_is_read_and_cfg_attr_is_not() {
    let attrs = module_attrs("#[cfg(unix)]\n#[path = \"imp_unix.rs\"]\nmod imp;");
    assert_eq!(path_value(&attrs), Some("imp_unix.rs".to_owned()));
    let attrs = module_attrs("#[cfg_attr(unix, path = \"imp_unix.rs\")]\nmod imp;");
    assert_eq!(path_value(&attrs), None);
}

#[test]
fn doc_values_keep_their_lines_and_their_form() {
    let source = "/// One.\n/// Two.\n/** Block\n * line\n */\n#[doc = \"Explicit.\"]\n#[doc = include_str!(\"x.md\")]\n#[doc(hidden)]\nmod a {\n    //! Inner.\n}\n";
    let attrs = module_attrs(source);
    let outer = doc_values(&attrs, false);
    let texts: Vec<(&str, bool, u32, u32)> = outer
        .iter()
        .map(|value| {
            (
                value.text.as_str(),
                value.block,
                value.first_line,
                value.last_line,
            )
        })
        .collect();
    assert_eq!(
        texts,
        vec![
            (" One.", false, 1, 1),
            (" Two.", false, 2, 2),
            (" Block\n * line\n ", true, 3, 5),
            ("Explicit.", false, 6, 6),
        ]
    );
    let inner = doc_values(&attrs, true);
    assert_eq!(inner.len(), 1);
    assert_eq!(inner[0].text, " Inner.");
    assert_eq!(inner[0].first_line, 10);
}
