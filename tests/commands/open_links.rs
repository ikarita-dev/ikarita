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
fn a_changed_file_is_not_committed_and_the_date_is_the_committer_date() {
    let repo = TestRepo::with_example("example-shop");
    // The author date of 2025; the committer date of the harness (2026).
    repo.git(&[
        "commit",
        "-q",
        "--amend",
        "--no-verify",
        "--no-edit",
        "--date=2025-06-01T12:00:00Z",
    ]);
    repo.write("crates/shop-core/src/lib.rs", "//! Changed.\n");
    let (_, snapshot) = page(&repo, &[]);
    assert_eq!(snapshot["commit"]["date"], "2026-01-01T00:00:00Z");
    assert_eq!(
        snapshot["codeLinks"]["notCommitted"],
        serde_json::json!(["crates/shop-core/src/lib.rs"])
    );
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
