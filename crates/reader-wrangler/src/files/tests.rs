use super::{Chosen, candidates, choose, folder_of};

fn list(paths: &[&str]) -> Vec<String> {
    let mut list: Vec<String> = paths.iter().map(|path| (*path).to_owned()).collect();
    list.sort();
    list
}

#[test]
fn only_the_exact_names_outside_the_skipped_folders_are_candidates() {
    let files = list(&[
        "wrangler.toml",
        "a/wrangler.json",
        "a/wrangler.toml.bak",
        "a/my-wrangler.toml",
        "examples/w/wrangler.toml",
        "x/tests/wrangler.toml",
        "benches/wrangler.jsonc",
        "node_modules/p/wrangler.toml",
        ".wrangler/tmp/wrangler.json",
        "target/wrangler.toml",
        "vendor/wrangler.toml",
        "testdata/wrangler.toml",
        "workers/tests.d/wrangler.toml",
    ]);
    let found: Vec<&str> = candidates(&files).collect();
    assert_eq!(
        found,
        [
            "a/wrangler.json",
            "workers/tests.d/wrangler.toml",
            "wrangler.toml"
        ]
    );
}

#[test]
fn each_folder_has_one_file_in_the_order_of_wrangler() {
    let files = list(&[
        "a/wrangler.toml",
        "a/wrangler.jsonc",
        "a/wrangler.json",
        "b/wrangler.toml",
        "b/wrangler.jsonc",
        "c/wrangler.toml",
    ]);
    assert_eq!(
        choose(&files),
        Chosen {
            files: list(&["a/wrangler.json", "b/wrangler.jsonc", "c/wrangler.toml"]),
            replaced: list(&["a/wrangler.jsonc", "a/wrangler.toml", "b/wrangler.toml"]),
        }
    );
}

#[test]
fn the_folder_of_a_file_in_the_root_is_dot() {
    assert_eq!(folder_of("wrangler.toml"), ".");
    assert_eq!(folder_of("a/b/wrangler.toml"), "a/b");
}
