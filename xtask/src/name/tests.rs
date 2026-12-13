use super::check;
use crate::test_repo::TestRepo;

fn findings(repo: &TestRepo) -> Vec<String> {
    repo.track_all();
    check(repo.root(), &repo.env()).expect("the task runs")
}

fn assert_passes(path: &str, text: &str) {
    let repo = TestRepo::new();
    repo.write(path, text);
    assert_eq!(findings(&repo), Vec::<String>::new(), "{path}: {text}");
}

fn assert_fails(path: &str, text: &str) -> Vec<String> {
    let repo = TestRepo::new();
    repo.write(path, text);
    let found = findings(&repo);
    assert!(!found.is_empty(), "{path} must fail: {text}");
    found
}

#[test]
fn the_name_in_a_rust_string_fails() {
    let found = assert_fails(
        "src/main.rs",
        "fn main() {\n    println!(\"ikarita\");\n}\n",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("src/main.rs:2:"), "{found:?}");
}

#[test]
fn the_name_in_any_case_fails() {
    assert_fails("src/a.rs", "// Ikarita draws the map.\n");
    assert_fails("src/a.rs", "const KEY: &str = \"IKARITA_HOOK_RUNNING\";\n");
    assert_fails(
        "crates/view/files/js/a.js",
        "const key = 'ikarita.ground';\n",
    );
}

#[test]
fn each_line_with_the_name_is_one_finding() {
    let found = assert_fails("src/a.rs", "// ikarita\n// ok\n// ikarita and ikarita\n");
    assert_eq!(found.len(), 2, "{found:?}");
}

#[test]
fn the_name_in_name_rs_of_the_model_passes() {
    assert_passes(
        "crates/model/src/name.rs",
        "macro_rules! product_name { () => { \"ikarita\" } }\n",
    );
}

#[test]
fn the_name_in_another_name_rs_fails() {
    assert_fails("crates/core/src/name.rs", "const N: &str = \"ikarita\";\n");
}

#[test]
fn the_name_outside_the_files_of_the_code_passes() {
    for path in [
        "README.md",
        ".github/workflows/ci.yml",
        ".github/workflows/release.yml",
        "LICENSE-MIT",
        "docs/spec/a.toml",
        "testdata/examples/one/src/lib.rs",
        "share-service/assets/v/0.1.0/view.js",
        "Cargo.lock",
        "notes.txt",
    ] {
        assert_passes(path, "The ikarita tool.\n");
    }
}

#[test]
fn the_name_in_the_tests_passes() {
    assert_passes(
        "tests/commands/map.rs",
        "assert_eq!(out, \"ikarita: done\");\n",
    );
    assert_passes("share-service/tests/a.rs", "let x = \"ikarita\";\n");
    assert_passes("crates/core/src/tests.rs", "let x = \"ikarita\";\n");
}

#[test]
fn a_rust_path_of_a_crate_passes() {
    assert_passes(
        "src/main.rs",
        "use ikarita_model::NAME;\nconst U: &str = concat!(\"https://\", ikarita_model::product_name!(), \".dev\");\n",
    );
}

#[test]
fn a_path_of_the_crate_of_the_binary_passes() {
    assert_passes(
        "src/main.rs",
        "use ikarita::errors::ErrorMessage;\nfn main() {\n    ikarita::quiet_panics();\n}\n",
    );
    assert_fails("src/main.rs", "fn main() {\n    let ikarita = 1;\n}\n");
    assert_fails("src/main.rs", "const P: &str = \"ikarita::x\";\n");
}

#[test]
fn a_crate_name_with_no_path_in_rust_fails() {
    assert_fails("src/main.rs", "const C: &str = \"ikarita_model\";\n");
}

#[test]
fn the_names_of_crates_in_a_cargo_toml_pass() {
    assert_passes(
        "Cargo.toml",
        "[package]\nname = \"ikarita\"\nversion = \"0.1.0\"\n\n\
         [[bin]]\nname = \"ikarita\"\n\n\
         [dependencies]\n\
         ikarita-model = { path = \"crates/model\", version = \"=0.1.0\" }\n\
         model = { package = \"ikarita-model\", path = \"crates/model\" }\n\n\
         [dev-dependencies]\nikarita-core = { path = \"crates/core\" }\n\n\
         [target.'cfg(unix)'.dependencies]\nikarita-exec = { path = \"crates/exec\" }\n\n\
         [workspace.dependencies]\nikarita-git = { path = \"crates/git\" }\n\n\
         [dependencies.ikarita-view]\npath = \"crates/view\"\n\n\
         [dependencies.share]\npackage = \"ikarita-share\"\npath = \"crates/share\"\n",
    );
}

#[test]
fn the_repository_and_homepage_of_a_cargo_toml_pass() {
    assert_passes(
        "Cargo.toml",
        "[workspace.package]\nrepository = \"https://github.com/ikarita-dev/ikarita\"\n\n\
         [package]\nname = \"x\"\nhomepage = \"https://ikarita.dev\"\n",
    );
}

#[test]
fn the_crate_of_a_profile_override_passes() {
    assert_passes(
        "Cargo.toml",
        "[profile.dev.package.ikarita-reader-rust]\nopt-level = 3\n",
    );
    assert_fails(
        "Cargo.toml",
        "[profile.dev.package.x]\ndebug = \"ikarita\"\n",
    );
}

#[test]
fn the_name_elsewhere_in_a_cargo_toml_fails() {
    assert_fails(
        "Cargo.toml",
        "[package]\nname = \"x\"\ndescription = \"The ikarita tool.\"\n",
    );
    assert_fails(
        "crates/a/Cargo.toml",
        "# ikarita\n[package]\nname = \"x\"\n",
    );
    assert_fails(
        "Cargo.toml",
        "[dependencies]\nx = { path = \"crates/ikarita\" }\n",
    );
    assert_fails("Cargo.toml", "[features]\nikarita-extra = []\n");
}

#[test]
fn the_name_in_another_toml_file_fails() {
    assert_fails("deny.toml", "# The rules of ikarita.\n");
}

#[test]
fn the_wrangler_file_of_the_service_passes() {
    assert_passes("share-service/wrangler.toml", "name = \"ikarita-share\"\n");
}

#[test]
fn a_file_that_git_does_not_track_is_not_scanned() {
    let repo = TestRepo::new();
    repo.write("src/main.rs", "fn main() {}\n");
    repo.track_all();
    repo.write("src/new.rs", "// ikarita\n");
    assert_eq!(
        check(repo.root(), &repo.env()).expect("the task runs"),
        Vec::<String>::new()
    );
}

#[test]
fn a_comment_after_a_value_of_a_cargo_toml_is_scanned() {
    assert_fails("Cargo.toml", "[package]\nname = \"x\" # the ikarita tool\n");
    assert_fails(
        "Cargo.toml",
        "[package]\nrepository = \"https://example.com/x\" # ikarita\n",
    );
    assert_fails(
        "Cargo.toml",
        "[dependencies]\nikarita-model = { path = \"crates/model\" } # ikarita\n",
    );
    assert_fails(
        "Cargo.toml",
        "[dependencies.ikarita-view] # ikarita\npath = \"crates/view\"\n",
    );
}

#[test]
fn a_crate_name_after_use_or_extern_crate_passes() {
    assert_passes(
        "src/main.rs",
        "use ikarita_model;\npub use ikarita_core as core;\nextern crate ikarita_view;\nuse ikarita_git\n    ::Repo;\n",
    );
}

#[test]
fn a_crate_name_in_other_code_fails() {
    assert_fails("src/main.rs", "let ikarita_model = 1;\n");
    assert_fails("src/main.rs", "fn ikarita_thing() {}\n");
}

#[test]
fn a_crate_path_in_a_comment_passes() {
    assert_passes(
        "src/main.rs",
        "/// See [`ikarita_model::NAME`].\nfn f() {}\n",
    );
}

#[test]
fn a_crate_path_inside_a_string_fails() {
    assert_fails("src/main.rs", "const P: &str = \"ikarita_model::NAME\";\n");
    assert_fails(
        "src/main.rs",
        "const P: &str = r#\"a \"quote\"\nikarita_model::NAME\n\"#;\n",
    );
    assert_fails(
        "src/main.rs",
        "const P: &str = \"first line\n  use ikarita_model;\";\n",
    );
    assert_fails("src/main.rs", "const P: &[u8] = b\"ikarita_model::X\";\n");
}

#[test]
fn quotes_in_chars_and_lifetimes_do_not_start_a_string() {
    assert_passes(
        "src/main.rs",
        "const Q: char = '\"';\nfn f<'a>(x: &'a str) -> &'a str { x }\nconst E: char = '\\'';\nuse ikarita_model::NAME;\n",
    );
}
