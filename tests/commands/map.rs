//! `ikarita map` (10b, 10e "Each command", "map", "No partial map"): the
//! text and the JSON on `example-shop` and `example-fleet`, compared with
//! their expected files; a second run; `--dry-run`; a deleted part; and
//! no partial map.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::SystemTime;

use serde_json::Value;

use super::harness::{ONE_NAME, SETUP_LINES, TestRepo, example, files};
use super::help::binary_has;

/// The expected committed map of the example, with the version of the
/// build in its README (the expected files have `0.0.0`, 09e).
pub fn expected_map(name: &str) -> BTreeMap<String, Vec<u8>> {
    let mut map = files(&example(name).join("expected/docs/ikarita"));
    if let Some(readme) = map.get_mut("README.md") {
        let text = String::from_utf8_lossy(readme).replace(
            "x-ikarita-version: \"0.0.0\"",
            &format!("x-ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION")),
        );
        *readme = text.into_bytes();
    }
    map
}

/// The expected map data of the example.
pub fn expected_data(name: &str) -> Value {
    let text = fs::read_to_string(example(name).join("expected/map.json")).expect("map.json");
    serde_json::from_str(&text).expect("map.json parses")
}

/// The counts of the descriptions of the map data: n and m.
fn descriptions(data: &Value) -> (usize, usize) {
    let parts = data["parts"].as_array().expect("parts");
    let stores = ["d1", "r2", "kv", "queue", "durable-object"];
    let code: Vec<&Value> = parts
        .iter()
        .filter(|part| !stores.contains(&part["kind"].as_str().unwrap_or_default()))
        .collect();
    let none = code
        .iter()
        .filter(|part| part["description"].is_null())
        .count();
    (none, code.len())
}

/// The last lines while the first map waits for a commit (10b, line 4).
const COMMIT: &str = "To commit the map, you can run:\n  git add docs/ikarita .github/workflows/ikarita.yml\n  git commit -m \"Add the ikarita map\"\n";

fn first_map_text(name: &str, dry_run: bool) -> String {
    let map = expected_map(name);
    let mut text = String::new();
    for path in map.keys() {
        text.push_str(&format!("new       docs/ikarita/{path}\n"));
    }
    let numbers = format!("{} new, 0 changed, 0 deleted, 0 unchanged.", map.len());
    if dry_run {
        text.push_str(&format!("Nothing was written (--dry-run): {numbers}\n"));
    } else {
        text.push_str(&format!("Wrote the map in docs/ikarita/: {numbers}\n"));
    }
    let (none, code) = descriptions(&expected_data(name));
    if none != 0 {
        text.push_str(&count_line(none, code));
    }
    if dry_run {
        text.push_str("This repository has no map yet.");
        if binary_has("hook") {
            text.push_str(
                " Without --dry-run, the command also installs the git hooks and writes the CI job file.",
            );
        }
        text.push('\n');
    } else {
        text.push_str(COMMIT);
    }
    text
}

fn modified_times(repo: &TestRepo) -> BTreeMap<String, SystemTime> {
    repo.map_folder()
        .keys()
        .map(|path| {
            let meta = fs::metadata(repo.root.join("docs/ikarita").join(path)).expect("a file");
            (path.clone(), meta.modified().expect("a time"))
        })
        .collect()
}

fn each_example_in_text_and_json(name: &str) {
    let repo = TestRepo::with_example(name);
    let ran = repo.run(&["map", "--dry-run"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert_eq!(ran.stdout, first_map_text(name, true));
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    assert_eq!(ran.code, Some(0));
    assert!(
        ran.stdout.ends_with(&data_at_its_depth(name)),
        "the bytes of data are not map.json at its depth"
    );
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let result = &document["map"];
    assert_eq!(result["data"], expected_data(name));
    assert_eq!(result["dryRun"], true);
    assert_eq!(result["first"], true);
    assert!(repo.map_folder().is_empty(), "--dry-run wrote a file");
    let ran = repo.run(&["map"]);
    // The first map does the setup of 11b; a later map does not (10e).
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), SETUP_LINES));
    assert_eq!(ran.stdout, first_map_text(name, false));
    assert_eq!(repo.map_folder(), expected_map(name));
    // A second run writes nothing and says that the map is current.
    let times = modified_times(&repo);
    let ran = repo.run(&["map"]);
    let (none, code) = descriptions(&expected_data(name));
    let count = if none == 0 {
        String::new()
    } else {
        count_line(none, code)
    };
    assert_eq!(
        ran.stdout,
        format!(
            "The map in docs/ikarita/ is current: {} files, nothing to write.\n{count}{COMMIT}",
            expected_map(name).len()
        )
    );
    assert_eq!(modified_times(&repo), times);
    let ran = repo.run(&["map", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let result = &document["map"];
    assert_eq!(result["first"], false);
    assert_eq!(result["dryRun"], false);
    assert_eq!(result["counts"]["unchanged"], expected_map(name).len());
    assert_eq!(result["counts"]["new"], 0);
    assert_eq!(result["counts"]["noDescription"], none);
    assert_eq!(result["counts"]["codeParts"], code);
    assert_eq!(
        result["counts"]["parts"],
        expected_data(name)["parts"].as_array().map_or(0, Vec::len)
    );
    let files = expected_map(name).len();
    let ran = repo.run(&["check"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert_eq!(
        ran.stdout,
        format!("The map in docs/ikarita/ is current: {files} files.\n")
    );
    let ran = repo.run(&["check", "--json"]);
    assert_eq!(ran.code, Some(0));
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["check"]["current"], true);
    assert_eq!(document["check"]["counts"]["same"], files);
}

/// The last bytes of the JSON of `map`: the key `data` with the bytes of
/// `expected/map.json` at the depth of the key (10a), then the ends of
/// the two objects.
fn data_at_its_depth(name: &str) -> String {
    let text = fs::read_to_string(example(name).join("expected/map.json")).expect("map.json");
    let mut lines = text.trim_end_matches('\n').split('\n');
    let mut data = format!("    \"data\": {}", lines.next().unwrap_or_default());
    for line in lines {
        data.push_str(&format!("\n    {line}"));
    }
    data.push_str("\n  }\n}\n");
    data
}

#[test]
fn map_on_example_shop() {
    each_example_in_text_and_json("example-shop");
}

#[test]
fn map_on_example_fleet() {
    each_example_in_text_and_json("example-fleet");
}

#[test]
fn dry_run_changes_no_byte_of_the_repository_and_of_git() {
    let repo = TestRepo::with_example("example-shop");
    let before = repo.all_files();
    assert_eq!(repo.run(&["map", "--dry-run"]).code, Some(0));
    assert_eq!(repo.run(&["map", "--dry-run", "--json"]).code, Some(0));
    assert!(repo.all_files() == before, "--dry-run changed a file");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.write("crates/shop-core/src/stock.rs", "//! Changed.\n");
    let before = repo.all_files();
    let ran = repo.run(&["map", "--dry-run"]);
    assert!(
        ran.stdout.starts_with("changed   docs/ikarita/"),
        "{}",
        ran.stdout
    );
    assert!(repo.all_files() == before, "--dry-run changed a file");
}

#[test]
fn the_page_of_a_part_that_no_longer_exists_is_deleted() {
    let repo = TestRepo::with_example("example-shop");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.commit_all();
    let lib = repo
        .read("crates/shop-core/src/lib.rs")
        .replace("mod stock;\n", "")
        .replace("pub use stock::Stock;\n", "");
    repo.write("crates/shop-core/src/lib.rs", &lib);
    fs::remove_file(repo.root.join("crates/shop-core/src/stock.rs")).expect("a removal");
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(
        ran.stdout
            .contains("deleted   docs/ikarita/crate/shop-core/stock.md\n"),
        "{}",
        ran.stdout
    );
    assert!(
        !repo
            .root
            .join("docs/ikarita/crate/shop-core/stock.md")
            .exists()
    );
    assert_eq!(repo.run(&["check"]).code, Some(0));
}

/// The names of the temporary files of the tool in the map folder.
fn temporary_files(repo: &TestRepo) -> Vec<String> {
    repo.map_folder()
        .into_keys()
        .filter(|path| {
            path.rsplit('/')
                .next()
                .is_some_and(|name| name.starts_with(".ikarita-"))
        })
        .collect()
}

#[test]
fn a_reader_error_writes_nothing() {
    let repo = TestRepo::with_example("example-shop");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let before = repo.map_folder();
    repo.write("crates/shop-core/src/stock.rs", "//! Changed.\n");
    for (path, text) in ONE_NAME {
        repo.write(path, text);
    }
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(2));
    assert!(
        ran.stderr
            .starts_with("ikarita: two parts have the stable name"),
        "{}",
        ran.stderr
    );
    assert_eq!(ran.stdout, "");
    assert!(repo.map_folder() == before, "a map file changed");
}

#[test]
fn a_write_that_fails_in_the_middle_changes_no_map_file() {
    let repo = TestRepo::with_example("example-shop");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let before = repo.map_folder();
    // The page of the crate changes first (in byte order), then the page
    // of the module in the read-only folder of the crate cannot be written.
    let stock = repo.read("crates/shop-core/src/stock.rs").replace(
        "//! When a product is in stock",
        "//! When a product is there",
    );
    repo.write("crates/shop-core/src/stock.rs", &stock);
    let locked = repo.root.join("docs/ikarita/crate/shop-core");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).expect("a mode");
    let ran = repo.run(&["map", "--json"]);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("a mode");
    if ran.code == Some(0) {
        super::harness::note("this user can write in a read-only folder");
        return;
    }
    assert_eq!(ran.code, Some(2));
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["error"]["code"], "write-failed");
    let message = document["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.starts_with("docs/ikarita/crate/shop-core/")
            && message.contains("cannot be written ("),
        "{message}"
    );
    assert!(repo.map_folder() == before, "a map file changed");
    assert_eq!(temporary_files(&repo), Vec::<String>::new());
}

/// A repository with only data stores has no code part: `map` prints no
/// line "0 of 0 parts" (10b, line 3: only when n is not 0).
#[test]
fn no_count_of_descriptions_with_no_code_part() {
    let repo = TestRepo::with_example("wrangler-all-kinds");
    for args in [&["map", "--dry-run"][..], &["map"], &["map"]] {
        let ran = repo.run(args);
        assert_eq!(ran.code, Some(0), "{}", ran.stderr);
        assert!(
            !ran.stdout.contains("have no description"),
            "{}",
            ran.stdout
        );
    }
}

/// The count line of `map` (10b).
fn count_line(none: usize, code: usize) -> String {
    let verb = if none == 1 { "has" } else { "have" };
    format!(
        "{none} of {code} parts {verb} no description. Write one with: ikarita describe <part> \"<what it does>\"\n"
    )
}
