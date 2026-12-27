//! The links to the code and the date of `HEAD` in the snapshot of `open
//! --out` (12e, "A place in the code"; 14a, `commit`, `codeLinks` and
//! "What a snapshot must never hold", 5; 12g, "The links to the code"),
//! and the start position (12f; audit of M3, finding 4).

use std::fs;

use serde_json::Value;

use super::harness::TestRepo;

/// The page of `open --out` with the arguments, and its snapshot.
fn page(repo: &TestRepo, more: &[&str]) -> (String, Value) {
    let mut args = vec!["open", "--out", "../tmp/map.html"];
    args.extend(more);
    let ran = repo.run(&args);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    let start =
        page.find("id=\"ikarita-data\">").expect("the data block") + "id=\"ikarita-data\">".len();
    let end = start + page[start..].find("</script>").expect("its end");
    let snapshot = serde_json::from_str(&page[start..end]).expect("the snapshot parses");
    (page, snapshot)
}

fn head(repo: &TestRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

/// A branch of `origin` that contains the commit, as a fetch makes it.
fn on_origin(repo: &TestRepo, branch: &str, commit: &str) {
    repo.git(&[
        "update-ref",
        &format!("refs/remotes/origin/{branch}"),
        commit,
    ]);
}

#[test]
fn the_links_have_the_two_checked_names_and_the_commit() {
    let repo = TestRepo::with_example("example-shop");
    let first = head(&repo);
    repo.git(&[
        "remote",
        "add",
        "origin",
        "https://github.com/example-org/example-shop.git",
    ]);
    // No branch of `origin` contains `HEAD` yet: the web has no such commit.
    let (_, snapshot) = page(&repo, &[]);
    assert_eq!(snapshot["codeLinks"]["now"], Value::Null);
    assert_eq!(snapshot["codeLinks"]["before"], Value::Null);
    on_origin(&repo, "main", &first);
    let (_, snapshot) = page(&repo, &[]);
    let base = |commit: &str| format!("https://github.com/example-org/example-shop/blob/{commit}/");
    assert_eq!(snapshot["codeLinks"]["now"], base(&first).as_str());
    // A second commit that only a local branch has: `now` is null, and
    // `before` (the compared point) is the first commit.
    repo.write("crates/shop-core/src/extra.rs", "//! Extra.\n");
    repo.commit_all();
    let (_, snapshot) = page(&repo, &["--since", &first]);
    assert_eq!(snapshot["codeLinks"]["now"], Value::Null);
    assert_eq!(snapshot["codeLinks"]["before"], base(&first).as_str());
    on_origin(&repo, "feature/x", &head(&repo));
    let (_, snapshot) = page(&repo, &["--since", &first]);
    assert_eq!(snapshot["codeLinks"]["now"], base(&head(&repo)).as_str());
}

#[test]
fn an_address_with_a_user_or_another_host_gives_no_link_and_is_never_copied() {
    let repo = TestRepo::with_example("example-shop");
    let commit = head(&repo);
    on_origin(&repo, "main", &commit);
    repo.git(&[
        "remote",
        "add",
        "origin",
        "https://user:secret@github.com/example-org/example-shop.git",
    ]);
    for (address, accepted) in [
        (
            "https://user:secret@github.com/example-org/example-shop.git",
            false,
        ),
        ("https://user:secret@example.invalid/x.git", false),
        ("git@example.invalid:example-org/example-shop.git", false),
        (
            "https://github.com:8443/example-org/example-shop.git",
            false,
        ),
        ("git@github.com:example-org/example-shop.git", true),
        ("ssh://git@github.com/example-org/example-shop", true),
    ] {
        repo.git(&["remote", "set-url", "origin", address]);
        let (page, snapshot) = page(&repo, &[]);
        let expected = format!("https://github.com/example-org/example-shop/blob/{commit}/");
        if accepted {
            assert_eq!(snapshot["codeLinks"]["now"], expected.as_str(), "{address}");
        } else {
            assert_eq!(snapshot["codeLinks"]["now"], Value::Null, "{address}");
        }
        for text in ["secret", "user:", "example.invalid", "8443", "git@", "ssh:"] {
            assert!(!page.contains(text), "the page holds {text} of {address}");
        }
    }
}

#[test]
fn a_changed_file_of_the_map_is_not_committed_and_has_no_link() {
    let repo = TestRepo::with_example("example-shop");
    let commit = head(&repo);
    repo.git(&[
        "remote",
        "add",
        "origin",
        "https://github.com/example-org/example-shop.git",
    ]);
    on_origin(&repo, "main", &commit);
    repo.write("crates/shop-core/src/lib.rs", "//! Changed.\n");
    let (page, snapshot) = page(&repo, &[]);
    assert_eq!(
        snapshot["codeLinks"]["notCommitted"],
        serde_json::json!(["crates/shop-core/src/lib.rs"])
    );
    // The page makes no link to the changed file (12e): the snapshot
    // names it in `notCommitted`, and the page script tests that list.
    assert_eq!(
        snapshot["codeLinks"]["now"],
        format!("https://github.com/example-org/example-shop/blob/{commit}/").as_str()
    );
    assert!(page.contains("[...links.notCommitted].some((file) => file === path"));
    // D162: the commit is its full name only.
    let commit = snapshot["commit"].as_object().expect("the commit");
    assert_eq!(commit.keys().collect::<Vec<_>>(), ["id"]);
}

#[test]
fn the_start_position_is_the_canonical_text_of_the_argument() {
    let repo = TestRepo::with_example("example-shop");
    for (given, start) in [
        (
            "sel=module:shop-api::auth&open=crate:shop-api&view=impact",
            "view=impact&open=crate:shop-api&sel=module:shop-api::auth",
        ),
        ("view=structure", ""),
        (
            "view=change&open=crate:shop-api",
            "view=change&open=crate:shop-api",
        ),
        ("#open=", ""),
    ] {
        let (_, snapshot) = page(&repo, &[given]);
        assert_eq!(snapshot["start"], start, "{given}");
    }
}

/// 14a, "What a snapshot must never hold", 7: a file that the map does
/// not name is nowhere in the page, even when it is not committed.
#[test]
fn an_untracked_file_that_the_map_does_not_name_is_nowhere_in_the_page() {
    let repo = TestRepo::with_example("example-shop");
    repo.write("hr/salary-of-a-person.xlsx", "x\n");
    repo.write("acquisition-plan.txt", "x\n");
    repo.write("crates/shop-core/src/lib.rs.new", "x\n");
    let (page, snapshot) = page(&repo, &[]);
    assert_eq!(snapshot["uncommitted"], true);
    assert_eq!(snapshot["codeLinks"]["notCommitted"], serde_json::json!([]));
    for text in ["salary-of-a-person", "acquisition-plan", "lib.rs.new"] {
        assert!(!page.contains(text), "the page holds {text}");
    }
}

/// 12e, step 5: a file that only a place of a relation or only an entry
/// point names is in `notCommitted`; an unrelated file and a renamed
/// file that the map does not name are not.
#[test]
fn a_changed_file_that_only_a_relation_or_an_entry_point_names_is_not_committed() {
    let repo = TestRepo::with_example("example-shop");
    // Only the place of a relation names `crates/shop-api/Cargo.toml`.
    let manifest = repo.read("crates/shop-api/Cargo.toml");
    repo.write(
        "crates/shop-api/Cargo.toml",
        &format!("{manifest}# changed\n"),
    );
    // Only an entry point names `crates/shop-admin/src/main.rs`.
    let main = repo.read("crates/shop-admin/src/main.rs");
    repo.write(
        "crates/shop-admin/src/main.rs",
        &format!("{main}// changed\n"),
    );
    // A rename: the new path is a place of the map, the old one is not.
    std::fs::create_dir(repo.root.join("crates/shop-core/src/stock")).expect("a folder");
    repo.git(&[
        "mv",
        "crates/shop-core/src/stock.rs",
        "crates/shop-core/src/stock/mod.rs",
    ]);
    repo.write("notes.txt", "x\n");
    let (_, snapshot) = page(&repo, &[]);
    assert_eq!(
        snapshot["codeLinks"]["notCommitted"],
        serde_json::json!([
            "crates/shop-admin/src/main.rs",
            "crates/shop-api/Cargo.toml",
            "crates/shop-core/src/stock/mod.rs"
        ])
    );
}
