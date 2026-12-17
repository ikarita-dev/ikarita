use crate::support::repo;

#[test]
fn the_configuration_of_a_list() {
    let repo = repo(&[
        ("package.json", r#"{ "name": "a" }"#),
        ("node_modules/x/package.json", r#"{ "name": "x" }"#),
        ("crates/a/Cargo.toml", "[package]"),
        (
            "site/index.html",
            "<!doctype html><script src=\"/a.js\"></script>",
        ),
        ("wrangler.toml", "main = \"src/index.ts\""),
        ("src/index.ts", ""),
    ]);
    assert_eq!(repo.packages.keys().copied().collect::<Vec<_>>(), ["."]);
    assert!(repo.manifests.contains("crates/a"));
    assert_eq!(repo.scripts["site/index.html"], ["/a.js"]);
    assert!(repo.pages.contains("site/index.html"));
    assert_eq!(repo.workers[0].mains, ["src/index.ts"]);
    assert!(repo.has_folder("crates") && repo.has_folder(".") && !repo.has_folder("dist"));
}
