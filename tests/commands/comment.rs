//! `comment` (37b) in a repository with a pull request: the commit that it
//! compares with, the text and the JSON, and what goes on which stream.

use serde_json::Value;

use super::harness::{Ran, TestRepo};
use super::help::spec_block;

const RUST: &str = "rust-request-library";

/// The example with a branch `work` that changes a file, and a later commit
/// of another person on `main`.
fn with_branch(change: impl FnOnce(&TestRepo)) -> TestRepo {
    let repo = TestRepo::with_example(RUST);
    repo.git(&["branch", "-M", "main"]);
    repo.git(&["checkout", "-q", "-b", "work"]);
    change(&repo);
    repo.commit_all();
    repo.git(&["checkout", "-q", "main"]);
    let other = repo.read("src/notify.rs");
    repo.write("src/notify.rs", &format!("{other}\nfn other() {{}}\n"));
    repo.commit_all();
    repo.git(&["checkout", "-q", "work"]);
    repo
}

/// The clock of the app says another hour: `today` uses no table.
fn change_clock(repo: &TestRepo) {
    let text = repo.read("src/clock.rs").replace("\"today\"", "\"now\"");
    repo.write("src/clock.rs", &text);
}

fn text(ran: &Ran) -> &str {
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    &ran.stdout
}

#[test]
fn the_help_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    let help = spec_block("37b-comment-command.md", None, "# The help");
    for args in [&["comment", "--help"][..], &["help", "comment"]] {
        assert_eq!(repo.run(args).stdout, help, "{args:?}");
    }
}

#[test]
fn a_ci_job_and_the_branch_of_a_person_give_the_same_change() {
    let repo = with_branch(change_clock);
    let head = repo.git(&["rev-parse", "--short=7", "HEAD"]);
    let since = repo.run(&["comment", "--since", "main"]);
    let said = text(&since);
    // The commit of the other person on `main` is no change of this branch.
    assert!(said.contains("\n**1 part changed. "), "{said}");
    assert!(said.contains(" the changed code.**\n"), "{said}");
    assert!(said.contains("| `src/clock.rs`<br>The time as the desk shows it. |"));
    assert!(said.contains(&format!("read the code of {}, with no LLM.", head.trim())));
    assert!(!said.contains("notify"));
    // The checkout of a CI job is the merge of the pull request.
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&["merge", "-q", "--no-ff", "--no-verify", "-m", "m", "work"]);
    // GitHub gives the name of the branch that gets the change.
    let merge = repo.run_with(&["comment"], &[("GITHUB_BASE_REF", &"main".into())]);
    assert_eq!(text(&merge), said);
    assert!(said.contains(
        "\nTo see this change on the map, run `ikarita open --since main` in this branch.\n"
    ));
}

#[test]
fn the_command_writes_nothing_and_says_that_the_work_is_not_committed() {
    let repo = with_branch(change_clock);
    repo.write(
        "src/clock.rs",
        "pub fn today() -> String { String::new() }\npub fn hour() -> u32 { 9 }\n",
    );
    let before = repo.all_files();
    let ran = repo.run(&["comment", "--since", "HEAD"]);
    assert!(text(&ran).contains(" and the changes that are not committed, with no LLM."));
    assert_eq!(ran.stderr, "");
    assert_eq!(repo.all_files(), before);
}

#[test]
fn the_json_has_the_text_and_the_same_facts() {
    let repo = with_branch(change_clock);
    let ran = repo.run(&["comment", "--since", "main", "--json"]);
    let value: Value = serde_json::from_str(text(&ran)).expect("one document");
    let own = &value["comment"];
    let said = repo.run(&["comment", "--since", "main"]).stdout;
    assert_eq!(own["text"], said);
    assert_eq!(own["urls"]["known"], "yes");
    assert_eq!(own["urls"]["runChangedCode"], true);
    assert_eq!(own["parts"][0]["path"], "src/clock.rs");
    let check = own["urls"]["check"].as_array().expect("a list").len();
    assert!(said.contains(&format!("{check} of {} URLs", own["urls"]["total"])));
}

/// The box of `routes/` in the picture has only the URLs of its own files
/// (D1071): here 11. The comment has the number of the App.
#[test]
fn the_number_of_all_urls_is_the_number_of_the_app() {
    let repo = TestRepo::with_example("php-laravel-theatre");
    let app = repo.read("bootstrap/app.php");
    let web = "web: __DIR__.'/../routes/web.php'";
    let app = app.replace(web, &format!("{web}, health: '/up'"));
    repo.write("bootstrap/app.php", &app);
    repo.commit_all();
    let show = "app/Http/Controllers/ShowController.php";
    let text_of_show = repo.read(show).replace("'about'", "'other'");
    repo.write(show, &text_of_show);
    let ran = repo.run(&["comment", "--since", "HEAD"]);
    assert!(text(&ran).contains(" of 12 URLs "), "{}", ran.stdout);
}

#[test]
fn a_change_of_tests_and_documents_has_no_comment() {
    let repo = with_branch(|repo| {
        repo.write("tests/a.rs", "#[test]\nfn a() {}\n");
        repo.write("NOTES.md", "# Notes\n");
    });
    let ran = repo.run(&["comment", "--since", "main"]);
    assert_eq!((ran.code, &*ran.stdout), (Some(0), ""));
    assert_eq!(
        ran.stderr,
        "ikarita: no part of the app changed, so there is no comment.\n"
    );
    let ran = repo.run(&["comment", "--since", "main", "--json"]);
    let value: Value = serde_json::from_str(text(&ran)).expect("one document");
    assert_eq!(value["comment"]["text"], Value::Null);
}

#[test]
fn a_path_with_the_signs_of_markdown_calls_no_person() {
    let repo = with_branch(|repo| {
        let text = repo.read("src/main.rs");
        repo.write(
            "src/main.rs",
            &format!("#[path = \"a`@octocat`|b.rs\"]\nmod odd;\n{text}"),
        );
        repo.write(
            "src/a`@octocat`|b.rs",
            "//! Ask @octocat, see https://a.example\n",
        );
    });
    let ran = repo.run(&["comment", "--since", "main"]);
    let said = text(&ran);
    assert!(
        said.contains(
            "| `` src/a`@octocat`\\|b.rs `` (new)<br>Ask `@octocat,` see `https://a.example` |"
        ),
        "{said}"
    );
}

#[test]
fn no_commit_before_head_and_an_unknown_commit_are_errors() {
    let repo = TestRepo::with_example(RUST);
    let ran = repo.run(&["comment"]);
    assert_eq!((ran.code, &*ran.stdout), (Some(2), ""));
    assert_eq!(
        ran.stderr,
        "ikarita: there is no commit before HEAD to compare with. In a shallow clone, get one more commit (git fetch --deepen 1); else give --since <revision>.\n"
    );
    let ran = repo.run(&["comment", "--since", "nothing"]);
    assert_eq!(ran.code, Some(2));
    assert!(ran.stderr.contains("is not a commit of this repository"));
}
