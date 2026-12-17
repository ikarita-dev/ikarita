use super::Map;

fn node(text: &str) -> ikarita_jsonc::Node {
    ikarita_jsonc::parse(text).expect("valid JSON")
}

#[test]
fn exports_of_each_form() {
    let map = Map::of_exports(&node(r#""./dist/index.js""#));
    assert_eq!(map.find("."), Some(vec!["./dist/index.js".to_owned()]));
    let map = Map::of_exports(&node(
        r#"{ ".": "./dist/index.js", "./types": "./src/types.ts", "./gone": "./gone.js" }"#,
    ));
    assert_eq!(map.find("./types"), Some(vec!["./src/types.ts".to_owned()]));
    assert_eq!(map.find("./other"), None);
    let map = Map::of_exports(&node(
        r#"{ "default": "./d.js", "zz": "./z.js", "import": { "types": "./t.d.ts", "node": "./n.js" }, "aa": null }"#,
    ));
    assert_eq!(
        map.find("."),
        Some(vec![
            "./t.d.ts".to_owned(),
            "./n.js".to_owned(),
            "./d.js".to_owned(),
            "./z.js".to_owned()
        ])
    );
}

#[test]
fn the_longest_text_before_the_star_wins() {
    let map = Map::of_paths(&node(
        r#"{ "@/*": ["../src/*"], "@/ui/*": ["../none/*", "../src/ui-kit/*"], "money": ["../src/money.ts"] }"#,
    ));
    assert_eq!(map.find("@/cart"), Some(vec!["../src/cart".to_owned()]));
    assert_eq!(
        map.find("@/ui/Button"),
        Some(vec![
            "../none/Button".to_owned(),
            "../src/ui-kit/Button".to_owned()
        ])
    );
    assert_eq!(map.find("money"), Some(vec!["../src/money.ts".to_owned()]));
    assert_eq!(map.find("other"), None);
}

#[test]
fn imports_keep_only_hash_keys_and_null_gives_no_target() {
    let map = Map::of_imports(&node(
        r##"{ "#db": { "node": "./src/db.ts", "default": null }, "x": "./x.js" }"##,
    ));
    assert_eq!(map.keys.len(), 1);
    assert_eq!(map.find("#db"), Some(vec!["./src/db.ts".to_owned()]));
}

#[test]
fn the_limits_of_patterns_and_targets() {
    let keys: Vec<String> = (0..1_001)
        .map(|n| format!(r#""./k{n}": "./v.js""#))
        .collect();
    let map = Map::of_exports(&node(&format!("{{{}}}", keys.join(","))));
    assert_eq!(map.keys.len(), 1_000);
    assert!(map.over_limit);
    let targets: Vec<String> = (0..101).map(|n| format!(r#""./t{n}.js""#)).collect();
    let map = Map::of_exports(&node(&format!("[{}]", targets.join(","))));
    assert_eq!(map.find(".").map(|t| t.len()), Some(100));
    assert!(map.over_limit);
}
