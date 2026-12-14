//! The variables of git of a hook (second verification of the audit of
//! M1, item 3): git reads a relative `GIT_INDEX_FILE` from the top of the
//! working folder, also when the command runs in a folder below it.

use serde_json::Value;

use super::harness::{TestRepo, ran};

#[test]
fn a_relative_index_of_a_hook_is_read_from_the_top_of_the_working_folder() {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"victim\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("src/lib.rs", "pub mod m;\n");
    repo.write("src/m.rs", "pub fn f() {}\n");
    repo.write(".gitignore", "src/m.rs\n");
    repo.git(&["add", "-f", "."]);
    let mut command = repo.command(&["map", "--dry-run", "--json"]);
    command
        .current_dir(repo.root.join("src"))
        .env("GIT_INDEX_FILE", ".git/index");
    let ran = ran(command.output().expect("the binary runs"));
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let names: Vec<&str> = document["map"]["data"]["parts"]
        .as_array()
        .expect("parts")
        .iter()
        .filter_map(|part| part["name"].as_str())
        .collect();
    assert_eq!(names, ["crate:victim", "module:victim::m"]);
}
