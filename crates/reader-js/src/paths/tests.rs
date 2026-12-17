use super::*;

#[test]
fn a_path_from_a_folder_never_leaves_the_repository() {
    assert_eq!(join("web/src", "./a").as_deref(), Some("web/src/a"));
    assert_eq!(
        join("web/src", "../lib/b.ts").as_deref(),
        Some("web/lib/b.ts")
    );
    assert_eq!(join("web", "..").as_deref(), Some("."));
    assert_eq!(join(".", "./").as_deref(), Some("."));
    assert_eq!(join(".", "a//b/./c").as_deref(), Some("a/b/c"));
    assert_eq!(join("web", "../../x"), None);
    assert_eq!(join(".", "../../../etc/x"), None);
}

#[test]
fn the_kinds_of_files_come_from_the_extension_in_lowercase() {
    for path in [
        "a.ts", "b/c.tsx", "d.mts", "e.cts", "f.js", "g.jsx", "h.mjs", "i.cjs",
    ] {
        assert!(is_code(path), "{path}");
    }
    assert!(!is_code("a.TS"));
    assert!(!is_code("a.json"));
    assert!(!is_code("ts"));
    assert!(is_typescript("a.tsx"));
    assert!(!is_typescript("a.jsx"));
    assert!(is_component("src/Menu.vue"));
    assert!(is_html("index.HTML"));
}

#[test]
fn folders_and_names() {
    assert_eq!(folder_of("a.ts"), ".");
    assert_eq!(folder_of("web/src/a.ts"), "web/src");
    assert_eq!(file_name("web/src/a.ts"), "a.ts");
    assert!(at_or_below(".", "a"));
    assert!(at_or_below("web", "web/a"));
    assert!(at_or_below("web", "web"));
    assert!(!at_or_below("web", "website/a"));
    let up: Vec<&str> = upward("a/b/c").collect();
    assert_eq!(up, ["a/b/c", "a/b", "a", "."]);
    assert_eq!(folders_below("web", "web/src/x/a.ts"), ["src", "x"]);
    assert_eq!(folders_below(".", "a.ts"), Vec::<&str>::new());
    assert!(is_skipped("node_modules/x/a.js"));
    assert!(is_skipped("web/.cache/a.js"));
    assert!(!is_skipped("web/src/a.js"));
}
