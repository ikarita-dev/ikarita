use super::*;

fn attribute(text: &str) -> Attribute {
    let item: syn::ItemStruct = syn::parse_str(&format!("{text} struct S;")).expect("parses");
    item.attrs.into_iter().next().expect("one attribute")
}

#[test]
fn the_path_of_an_attribute_must_match_exactly() {
    let attr = attribute("#[tauri::command]");
    assert!(attr_is(&attr, &[&["tauri", "command"]]));
    assert!(!attr_is(&attr, &[&["command"]]));
    assert!(!attr_is(
        &attribute("#[::tauri::command]"),
        &[&["tauri", "command"]]
    ));
    assert!(attr_is(
        &attribute("#[command(rename_all = \"x\")]"),
        &[&["command"], &["clap"]]
    ));
}

#[test]
fn a_key_value_is_a_string_literal_or_not() {
    let attr = attribute("#[tool(description = \"a, b\", name = \"place_order\")]");
    assert_eq!(
        key_value(&arguments(&attr), "name"),
        KeyValue::Text("place_order".to_owned())
    );
    assert_eq!(
        key_value(&arguments(&attr), "description"),
        KeyValue::Text("a, b".to_owned())
    );
    let other = attribute("#[tool(name = NAME)]");
    assert_eq!(key_value(&arguments(&other), "name"), KeyValue::Other);
    let raw = attribute("#[tool(name = r\"x\")]");
    assert_eq!(
        key_value(&arguments(&raw), "name"),
        KeyValue::Text("x".to_owned())
    );
    let call = attribute("#[tool(name = \"a\".into())]");
    assert_eq!(key_value(&arguments(&call), "name"), KeyValue::Other);
    let inside = attribute("#[tool(meta(name = \"a\"))]");
    assert_eq!(key_value(&arguments(&inside), "name"), KeyValue::Missing);
    assert_eq!(
        key_value(&arguments(&attribute("#[tool]")), "name"),
        KeyValue::Missing
    );
}

#[test]
fn a_word_is_one_whole_part() {
    let attr = attribute("#[command(subcommand, about = \"flatten\")]");
    assert!(has_word(&arguments(&attr), "subcommand"));
    assert!(!has_word(&arguments(&attr), "flatten"));
}

#[test]
fn a_derive_list_names_the_last_name_of_a_path() {
    let item: syn::ItemStruct =
        syn::parse_str("#[derive(Debug)] #[derive(clap::Parser, Clone)] struct S;")
            .expect("parses");
    assert!(derives(&item.attrs, "Parser"));
    assert!(derives(&item.attrs, "Debug"));
    assert!(!derives(&item.attrs, "clap"));
}
