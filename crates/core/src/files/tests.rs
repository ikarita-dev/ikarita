//! The files of each part (07a, "The files"; 02b, "The files of a part").

use std::collections::{BTreeMap, HashSet};

use ikarita_model::{NAME, PartFact};

use super::owned_files;
use crate::tests::kinds::{CRATE, D1, GO_MODULE, GO_PACKAGE, MODULE};
use crate::tests::{folder, part};

fn with(mut part: PartFact, folder_text: Option<&str>, own: &[&str]) -> PartFact {
    part.folder = folder_text.map(folder);
    // As the Rust reader does: a `mod` line declares the folder.
    part.folder_is_declared = part.kind.as_str() == MODULE.value && part.folder.is_some();
    part.own_files = own.iter().map(|path| (*path).to_owned()).collect();
    part
}

/// The files of each part that has at least one.
fn owners(files: &[&str], parts: &[PartFact], not_owned: &[&str]) -> BTreeMap<String, Vec<String>> {
    let files: Vec<String> = files.iter().map(|path| (*path).to_owned()).collect();
    let not_owned: HashSet<&str> = not_owned.iter().copied().collect();
    let parts: Vec<&PartFact> = parts.iter().collect();
    owned_files(&files, &parts, &not_owned)
        .into_iter()
        .filter(|(_, files)| !files.is_empty())
        .map(|(name, files)| (name.to_string(), files))
        .collect()
}

fn expect(list: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    list.iter()
        .map(|(name, files)| {
            (
                (*name).to_owned(),
                files.iter().map(|path| (*path).to_owned()).collect(),
            )
        })
        .collect()
}

fn root_crate() -> PartFact {
    with(
        part("crate:a", &CRATE, "Cargo.toml"),
        Some("."),
        &["Cargo.toml", "src/lib.rs"],
    )
}

#[test]
fn the_files_that_are_never_owned() {
    let map_page = format!("docs/{NAME}/README.md");
    let map_data = format!("docs/{NAME}/parts/a.svg");
    let ci_file = format!(".github/workflows/{NAME}.yml");
    let files = [
        "Cargo.toml",
        "src/lib.rs",
        map_page.as_str(),
        map_data.as_str(),
        ci_file.as_str(),
        "build.rs",
        "testdata/x.rs",
        "node_modules/x.js",
        "target/x.rs",
        "vendor/x.rs",
        ".cache/x.rs",
        "src/.hidden/x.rs",
        ".env",
        "src/.keep",
        "README.md",
        "src/notes.mdx",
        "Cargo.lock",
        "tools/go.sum",
        "src/main.rs",
    ];
    assert_eq!(
        owners(&files, &[root_crate()], &["build.rs"]),
        expect(&[("crate:a", &["Cargo.toml", "src/lib.rs", "src/main.rs"])])
    );
}

#[test]
fn a_file_in_the_module_folder_of_a_module_is_not_skipped() {
    let mut target = with(
        part("module:a::target", &MODULE, "src/target.rs"),
        Some("src/target"),
        &["src/target.rs"],
    );
    target.parent = Some(crate::tests::name("crate:a"));
    let files = [
        "Cargo.toml",
        "src/lib.rs",
        "src/target.rs",
        "src/target/inner.rs",
        "target/debug/x.rs",
        "src/target/.hidden.rs",
    ];
    assert_eq!(
        owners(&files, &[root_crate(), target], &[]),
        expect(&[
            ("crate:a", &["Cargo.toml", "src/lib.rs"]),
            (
                "module:a::target",
                &["src/target.rs", "src/target/inner.rs"]
            ),
        ])
    );
}

#[test]
fn when_two_parts_claim_a_file_the_first_stable_name_owns_it() {
    let b = with(
        part("crate:b", &CRATE, "Cargo.toml"),
        None,
        &["src/lib.rs", "src/b.rs"],
    );
    let files = ["Cargo.toml", "src/b.rs", "src/lib.rs"];
    assert_eq!(
        owners(&files, &[b, root_crate()], &[]),
        expect(&[
            ("crate:a", &["Cargo.toml", "src/lib.rs"]),
            ("crate:b", &["src/b.rs"]),
        ])
    );
}

#[test]
fn an_own_file_that_is_never_owned_is_not_claimed() {
    let a = with(
        part("crate:a", &CRATE, "Cargo.toml"),
        None,
        &["Cargo.toml", "build.rs"],
    );
    assert_eq!(
        owners(&["Cargo.toml", "build.rs"], &[a], &["build.rs"]),
        expect(&[("crate:a", &["Cargo.toml"])])
    );
}

#[test]
fn another_file_belongs_to_the_part_with_the_deepest_folder() {
    let nested = with(
        part("crate:b", &CRATE, "crates/b/Cargo.toml"),
        Some("crates/b"),
        &["crates/b/Cargo.toml"],
    );
    let files = [
        "Cargo.toml",
        "src/lib.rs",
        "crates/b/Cargo.toml",
        "crates/b/data/x.json",
        "crates/other.txt",
        "assets/logo.svg",
    ];
    assert_eq!(
        owners(&files, &[root_crate(), nested], &[]),
        expect(&[
            (
                "crate:a",
                &[
                    "Cargo.toml",
                    "assets/logo.svg",
                    "crates/other.txt",
                    "src/lib.rs"
                ]
            ),
            ("crate:b", &["crates/b/Cargo.toml", "crates/b/data/x.json"]),
        ])
    );
}

#[test]
fn on_the_same_folder_go_package_then_module_then_crate_then_go_module() {
    let go_module = with(part("go-module:.", &GO_MODULE, "go.mod"), Some("."), &[]);
    let package = with(part("go-package:.", &GO_PACKAGE, "main.go"), Some("."), &[]);
    let crate_part = with(part("crate:a", &CRATE, "Cargo.toml"), Some("."), &[]);
    let module = with(part("module:a::m", &MODULE, "m.rs"), Some("."), &[]);
    let files = ["x.txt"];
    let all = [
        go_module.clone(),
        package,
        crate_part.clone(),
        module.clone(),
    ];
    assert_eq!(
        owners(&files, &all, &[]),
        expect(&[("go-package:.", &["x.txt"])])
    );
    let all = [go_module.clone(), crate_part.clone(), module];
    assert_eq!(
        owners(&files, &all, &[]),
        expect(&[("module:a::m", &["x.txt"])])
    );
    let all = [go_module.clone(), crate_part];
    assert_eq!(
        owners(&files, &all, &[]),
        expect(&[("crate:a", &["x.txt"])])
    );
    assert_eq!(
        owners(&files, &[go_module], &[]),
        expect(&[("go-module:.", &["x.txt"])])
    );
}

#[test]
fn on_the_same_folder_and_kind_the_first_stable_name() {
    let b = with(part("crate:b", &CRATE, "Cargo.toml"), Some("x"), &[]);
    let a = with(part("crate:a", &CRATE, "Cargo.toml"), Some("x"), &[]);
    assert_eq!(
        owners(&["x/y.txt"], &[b, a], &[]),
        expect(&[("crate:a", &["x/y.txt"])])
    );
}

#[test]
fn a_file_with_no_candidate_belongs_to_no_part() {
    let nested = with(
        part("crate:b", &CRATE, "crates/b/Cargo.toml"),
        Some("crates/b"),
        &["crates/b/Cargo.toml"],
    );
    let store = with(part("d1:db", &D1, "wrangler.toml"), None, &[]);
    let found = owners(
        &["crates/b/Cargo.toml", "other/x.rs", "wrangler.toml"],
        &[nested, store],
        &[],
    );
    assert_eq!(found, expect(&[("crate:b", &["crates/b/Cargo.toml"])]));
}

#[test]
fn each_part_gets_a_list_also_when_it_is_empty() {
    let files = vec!["Cargo.toml".to_owned()];
    let store = part("d1:db", &D1, "wrangler.toml");
    let a = root_crate();
    let found = owned_files(&files, &[&a, &store], &HashSet::new());
    assert_eq!(found.len(), 2);
    assert_eq!(found[&crate::tests::name("d1:db")], Vec::<String>::new());
}

#[test]
fn a_skipped_folder_below_the_deepest_module_folder_is_skipped() {
    let mut routes = with(
        part("module:a::routes", &MODULE, "src/routes.rs"),
        Some("src/routes"),
        &["src/routes.rs"],
    );
    routes.parent = Some(crate::tests::name("crate:a"));
    let mut target = with(
        part("module:a::routes::target", &MODULE, "src/routes/target.rs"),
        Some("src/routes/target"),
        &["src/routes/target.rs"],
    );
    target.parent = Some(crate::tests::name("module:a::routes"));
    let files = [
        "Cargo.toml",
        "src/lib.rs",
        "src/routes.rs",
        "src/routes/node_modules/x.js",
        "src/routes/.cache/y",
        "src/routes/target.rs",
        "src/routes/target/z.rs",
        "src/routes/target/vendor/w.rs",
        "src/routes/x.rs",
    ];
    assert_eq!(
        owners(&files, &[root_crate(), routes, target], &[]),
        expect(&[
            ("crate:a", &["Cargo.toml", "src/lib.rs"]),
            ("module:a::routes", &["src/routes.rs", "src/routes/x.rs"]),
            (
                "module:a::routes::target",
                &["src/routes/target.rs", "src/routes/target/z.rs"]
            ),
        ])
    );
}

#[test]
fn a_markdown_file_is_found_in_any_case() {
    let files = [
        "Cargo.toml",
        "src/lib.rs",
        "NOTES.MD",
        "src/Guide.Mdx",
        "src/a.mdy",
    ];
    assert_eq!(
        owners(&files, &[root_crate()], &[]),
        expect(&[("crate:a", &["Cargo.toml", "src/a.mdy", "src/lib.rs"])])
    );
}
