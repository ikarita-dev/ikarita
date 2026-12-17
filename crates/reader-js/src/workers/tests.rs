use super::{chosen, worker};

#[test]
fn one_file_for_each_folder_in_the_order_of_wrangler() {
    let files: Vec<String> = [
        "a/wrangler.toml",
        "a/wrangler.jsonc",
        "b/wrangler.toml",
        "tests/wrangler.json",
        ".x/wrangler.json",
        "wrangler.jsonc",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(
        chosen(&files),
        ["a/wrangler.jsonc", "b/wrangler.toml", "wrangler.jsonc"]
    );
}

#[test]
fn the_main_and_the_served_folder_of_each_scope() {
    let json = br#"{
  // a comment
  "main": "crates/shop-worker/build/index.js",
  "assets": { "directory": "web/dist" },
  "env": { "staging": { "main": "src/other.ts" }, "x": {} },
}"#;
    let found = worker("wrangler.jsonc", json);
    assert_eq!(
        found.mains,
        ["crates/shop-worker/build/index.js", "src/other.ts"]
    );
    assert_eq!(found.served, ["web/dist"]);
    let toml = b"main = \"build/index.js\"\n[site]\nbucket = \"../web\"\n[env.a]\npages_build_output_dir = \"./out\"\n";
    let found = worker("worker/wrangler.toml", toml);
    assert_eq!(found.mains, ["worker/build/index.js"]);
    assert_eq!(found.served, ["web", "worker/out"]);
    assert_eq!(
        super::worker("w/wrangler.toml", b"main = [").mains,
        Vec::<String>::new()
    );
    let outside = super::worker("w/wrangler.json", br#"{ "main": "../../x.js" }"#);
    assert!(outside.mains.is_empty());
}
