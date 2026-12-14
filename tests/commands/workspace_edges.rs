//! The Rust workspaces at the edges (second verification of the audit of
//! M1): a broken `Cargo.toml` under a workspace whose name holds the words
//! of the error of cargo, the detail lines of an error of cargo, and a
//! package that cargo names at another path.

use super::harness::TestRepo;
use super::messages::assert_error;

const ROOT: &str = "[package]\nname = \"root\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
                    [workspace]\nmembers = [\"a\"]\n";
const MEMBER: &str = "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

/// A root package with a workspace of one member `a`.
fn workspace() -> TestRepo {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", ROOT);
    repo.write("src/lib.rs", "");
    repo.write("a/Cargo.toml", MEMBER);
    repo.write("a/src/lib.rs", "");
    repo
}

#[test]
fn a_broken_manifest_with_the_words_of_cargo_is_a_broken_manifest() {
    let repo = workspace();
    repo.write(
        "c/Cargo.toml",
        "[package]\nname = \"believes it's in a workspace when it's not\"\nversion = \"x\"\n",
    );
    repo.commit_all();
    for command in ["map", "check"] {
        let args: &[&str] = if command == "map" {
            &["map", "--dry-run"]
        } else {
            &["check"]
        };
        let text = repo.run(args);
        let json = repo.run(&[command, "--json"]);
        assert_error(
            &text,
            &json,
            "broken-manifest",
            "c/Cargo.toml: \"cargo metadata\" refused it. Repair the file, then run the command again.",
        );
        assert!(
            text.stderr
                .contains("invalid character ` ` in package name"),
            "{}",
            text.stderr
        );
    }
}

#[test]
fn a_package_that_its_workspace_does_not_list_is_an_entry() {
    let repo = workspace();
    repo.write(
        "c/Cargo.toml",
        "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("c/src/lib.rs", "");
    repo.commit_all();
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let readme = repo.read("docs/ikarita/README.md");
    assert!(
        readme.contains(
            "- Cargo packages under a workspace that does not include them\n  - [`c/Cargo.toml`](../../c/Cargo.toml)"
        ),
        "{readme}"
    );
}

#[test]
fn an_excluded_member_with_a_syntax_error_is_a_broken_manifest() {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        &ROOT.replace("members = [\"a\"]", "exclude = [\"b\"]"),
    );
    repo.write("src/lib.rs", "");
    repo.write(
        "b/Cargo.toml",
        "[package]\nname = \"believes it's in a workspace when it's not\"\n[\n",
    );
    repo.commit_all();
    let text = repo.run(&["map"]);
    let json = repo.run(&["map", "--json"]);
    assert_error(
        &text,
        &json,
        "broken-manifest",
        "b/Cargo.toml: \"cargo metadata\" refused it. Repair the file, then run the command again.",
    );
}

#[test]
fn the_detail_lines_of_cargo_name_the_path_from_the_root() {
    for path in ["Cargo.toml", "sub/Cargo.toml"] {
        let repo = TestRepo::new();
        repo.write(path, "[package");
        repo.commit_all();
        let text = repo.run(&["map", "--dry-run"]);
        let json = repo.run(&["map", "--dry-run", "--json"]);
        assert_error(
            &text,
            &json,
            "broken-manifest",
            &format!(
                "{path}: \"cargo metadata\" refused it. Repair the file, then run the command again."
            ),
        );
        let arrow = text
            .stderr
            .lines()
            .find(|line| line.trim_start().starts_with("-->"))
            .unwrap_or_else(|| panic!("{}", text.stderr));
        assert_eq!(
            arrow.trim_start(),
            format!("--> {path}:1:9"),
            "{}",
            text.stderr
        );
    }
}

/// The entries of `notLookedFor` of the map data, as text and path.
fn entries(repo: &TestRepo) -> Vec<(String, String)> {
    let ran = repo.run(&["map", "--dry-run", "--json"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let document: serde_json::Value = serde_json::from_str(&ran.stdout).expect("JSON");
    document["map"]["data"]["notLookedFor"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|entry| {
            (
                entry["text"].as_str().unwrap_or_default().to_owned(),
                entry["place"]["path"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            )
        })
        .collect()
}

#[test]
fn a_package_that_cargo_names_at_another_path_is_an_entry() {
    // cargo 1.99 and 1.100 print a path without the byte 0x7F.
    let repo = TestRepo::new();
    repo.write("a\u{7f}b/Cargo.toml", MEMBER);
    repo.write("a\u{7f}b/src/lib.rs", "");
    repo.commit_all();
    assert!(
        entries(&repo).contains(&(
            "Cargo packages that cargo names at another path".to_owned(),
            "a\u{7f}b/Cargo.toml".to_owned()
        )),
        "{:?}",
        entries(&repo)
    );
}

/// The names of the parts of the map data.
#[cfg(target_os = "macos")]
fn part_names(repo: &TestRepo) -> Vec<String> {
    let ran = repo.run(&["map", "--dry-run", "--json"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let document: serde_json::Value = serde_json::from_str(&ran.stdout).expect("JSON");
    document["map"]["data"]["parts"]
        .as_array()
        .expect("parts")
        .iter()
        .filter_map(|part| part["name"].as_str().map(str::to_owned))
        .collect()
}

/// On macOS a folder `cafe` + U+0301 (a decomposed `é`) is in the list
/// of git as the precomposed `café` (core.precomposeunicode), and the
/// disk gives the decomposed name. The crate is mapped with the spelling
/// of the list, alone and as a member that its workspace names with the
/// decomposed spelling (04a, step 5).
#[cfg(target_os = "macos")]
#[test]
fn a_decomposed_folder_name_on_macos_takes_the_spelling_of_the_list() {
    const VICTIM: &str = "[package]\nname = \"victim\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let decomposed = "cafe\u{301}";
    let alone = TestRepo::new();
    let member = TestRepo::new();
    member.write(
        "Cargo.toml",
        &format!("[workspace]\nmembers = [\"{decomposed}\"]\nresolver = \"2\"\n"),
    );
    for repo in [&alone, &member] {
        repo.write(&format!("{decomposed}/Cargo.toml"), VICTIM);
        repo.write(&format!("{decomposed}/src/lib.rs"), "//! The victim.\n");
        repo.commit_all();
        assert!(
            repo.git(&["-c", "core.quotepath=false", "ls-files"])
                .contains("caf\u{e9}/Cargo.toml"),
            "git lists the precomposed name"
        );
        assert!(
            part_names(repo).contains(&"crate:victim".to_owned()),
            "{:?} {:?}",
            part_names(repo),
            entries(repo)
        );
        assert!(
            !entries(repo)
                .iter()
                .any(|(text, _)| text == "Cargo packages that cargo names at another path"),
            "{:?}",
            entries(repo)
        );
        assert_eq!(repo.run(&["map"]).code, Some(0));
        repo.commit_all();
        let ran = repo.run(&["check"]);
        assert_eq!(ran.code, Some(0), "{} {}", ran.stdout, ran.stderr);
        assert!(ran.stdout.contains("is current"), "{}", ran.stdout);
    }
}
