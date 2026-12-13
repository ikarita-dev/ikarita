use super::check;
use crate::test_repo::TestRepo;

fn findings(repo: &TestRepo) -> Vec<String> {
    repo.track_all();
    check(repo.root(), &repo.env()).expect("the task runs")
}

#[test]
fn a_file_of_350_lines_passes() {
    let repo = TestRepo::new();
    repo.write_lines("src/main.rs", 350);
    assert_eq!(findings(&repo), Vec::<String>::new());
}

#[test]
fn a_file_of_351_lines_fails() {
    let repo = TestRepo::new();
    repo.write_lines("src/main.rs", 351);
    let found = findings(&repo);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("src/main.rs: 351 lines"), "{found:?}");
}

#[test]
fn a_last_line_with_no_new_line_counts() {
    let repo = TestRepo::new();
    repo.write("src/lib.rs", &format!("{}x", "x\n".repeat(350)));
    assert_eq!(findings(&repo).len(), 1);
}

#[test]
fn each_extension_of_the_code_counts() {
    let repo = TestRepo::new();
    for ext in ["rs", "js", "css", "html", "sh", "toml", "yml", "json"] {
        repo.write_lines(&format!("a/file.{ext}"), 351);
    }
    assert_eq!(findings(&repo).len(), 8);
}

#[test]
fn other_files_do_not_count() {
    let repo = TestRepo::new();
    for path in [
        "README.md",
        "notes.txt",
        "Cargo.lock",
        "package-lock.json",
        "tests/browser/package-lock.json",
        "npm-shrinkwrap.json",
        "docs/spec/big.toml",
        "testdata/examples/one/src/lib.rs",
        "share-service/assets/v/0.1.0/view.js",
    ] {
        repo.write_lines(path, 700);
    }
    assert_eq!(findings(&repo), Vec::<String>::new());
}

#[test]
fn a_file_that_git_does_not_track_does_not_count() {
    let repo = TestRepo::new();
    repo.write_lines("src/main.rs", 10);
    repo.track_all();
    repo.write_lines("src/new.rs", 400);
    assert_eq!(
        check(repo.root(), &repo.env()).expect("the task runs"),
        Vec::<String>::new()
    );
}

const EXCEPTIONS: &str = "xtask/line-exceptions.toml";

#[test]
fn a_listed_file_of_351_to_600_lines_passes() {
    let repo = TestRepo::new();
    repo.write_lines("src/table.rs", 600);
    repo.write(
        EXCEPTIONS,
        "# The files over 350 lines.\n\n\"src/table.rs\" = \"One table that reads best in one place.\"\n",
    );
    assert_eq!(findings(&repo), Vec::<String>::new());
}

#[test]
fn a_file_over_600_lines_fails_even_when_listed() {
    let repo = TestRepo::new();
    repo.write_lines("src/table.rs", 601);
    repo.write(EXCEPTIONS, "\"src/table.rs\" = \"A reason.\"\n");
    let found = findings(&repo);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("src/table.rs: 601 lines"), "{found:?}");
}

#[test]
fn a_listed_file_of_350_lines_or_less_fails() {
    let repo = TestRepo::new();
    repo.write_lines("src/table.rs", 350);
    repo.write(EXCEPTIONS, "\"src/table.rs\" = \"A reason.\"\n");
    let found = findings(&repo);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("350 lines"), "{found:?}");
    assert!(found[0].contains(EXCEPTIONS), "{found:?}");
}

#[test]
fn a_listed_file_that_is_not_a_file_of_the_code_fails() {
    let repo = TestRepo::new();
    repo.write_lines("src/main.rs", 10);
    repo.write(EXCEPTIONS, "\"src/gone.rs\" = \"A reason.\"\n");
    let found = findings(&repo);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("src/gone.rs:"), "{found:?}");
}

#[test]
fn a_broken_exceptions_file_is_an_error() {
    let repo = TestRepo::new();
    repo.write(EXCEPTIONS, "src/table.rs = 3\n");
    repo.track_all();
    assert!(check(repo.root(), &repo.env()).is_err());
}

#[test]
fn a_folder_that_is_not_a_git_repository_is_an_error() {
    // The folder home/ is next to the repository, not inside it, and git
    // looks for a repository only up to the ceiling of the test.
    let repo = TestRepo::new();
    assert!(check(&repo.folder().join("home"), &repo.env()).is_err());
}
