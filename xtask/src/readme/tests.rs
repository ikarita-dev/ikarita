use super::{PAGE, check, page_of, write};
use crate::test_repo::TestRepo;

const README: &str = "---\ntype: Readme\ntitle: x\n---\n\n# Tool\n\nText.\n";

fn findings(repo: &TestRepo) -> Vec<String> {
    check(repo.root(), &repo.env()).expect("the task runs")
}

#[test]
fn the_page_is_the_readme_without_its_front_matter() {
    assert_eq!(page_of(README), Ok("# Tool\n\nText.\n".to_owned()));
    // With no blank line after the closing line, nothing more is removed.
    assert_eq!(
        page_of("---\na: b\n---\n# Tool\n"),
        Ok("# Tool\n".to_owned())
    );
    // Only one blank line is removed.
    assert_eq!(
        page_of("---\na: b\n---\n\n\n# Tool\n"),
        Ok("\n# Tool\n".to_owned())
    );
    // A line that only starts with --- does not close the block.
    assert_eq!(
        page_of("---\na: ---\n----\n---\n\nBody\n"),
        Ok("Body\n".to_owned())
    );
}

#[test]
fn a_readme_with_no_closed_front_matter_is_refused() {
    for text in [
        "# Tool\n",
        "",
        "--- \na: b\n---\n",
        "---\na: b\n",
        "---\na: b\n---",
    ] {
        assert!(page_of(text).is_err(), "{text:?}");
    }
}

#[test]
fn a_page_with_the_same_bytes_passes() {
    let repo = TestRepo::new();
    repo.write("README.md", README);
    repo.write(PAGE, "# Tool\n\nText.\n");
    assert_eq!(findings(&repo), Vec::<String>::new());
}

#[test]
fn a_different_or_missing_page_fails_with_its_repair() {
    let repair = "crates-io.md is not README.md without its front matter (the lines from the first line --- to the next line ---, and one blank line after them). Run \"cargo xtask readme --write\", then commit crates-io.md.";
    for page in [Some("# Tool\n\nOld text.\n"), Some("# Tool\n\nText."), None] {
        let repo = TestRepo::new();
        repo.write("README.md", README);
        if let Some(page) = page {
            repo.write(PAGE, page);
        }
        assert_eq!(findings(&repo), vec![repair.to_owned()], "{page:?}");
    }
}

#[test]
fn a_readme_with_no_front_matter_fails() {
    let repo = TestRepo::new();
    repo.write("README.md", "# Tool\n");
    repo.write(PAGE, "# Tool\n");
    assert_eq!(
        findings(&repo),
        vec![
            "README.md has no front matter: its first line is not ---, or no later line is ---."
                .to_owned()
        ]
    );
}

#[test]
fn write_makes_the_page_and_the_check_then_passes() {
    let repo = TestRepo::new();
    repo.write("README.md", README);
    repo.write(PAGE, "old\n");
    assert_eq!(write(repo.root()).expect("it writes"), Vec::<String>::new());
    let page = std::fs::read_to_string(repo.root().join(PAGE)).expect("the page");
    assert_eq!(page, "# Tool\n\nText.\n");
    assert_eq!(findings(&repo), Vec::<String>::new());
}

#[test]
fn write_does_not_write_for_a_readme_with_no_front_matter() {
    let repo = TestRepo::new();
    repo.write("README.md", "# Tool\n");
    assert_eq!(write(repo.root()).expect("it runs").len(), 1);
    assert!(!repo.root().join(PAGE).exists());
}

/// The README and the page of this repository agree.
#[test]
fn the_page_of_this_repository_is_current() {
    let root = crate::repository_root().expect("the root");
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README.md");
    let page = std::fs::read_to_string(root.join(PAGE)).expect("crates-io.md");
    assert_eq!(page_of(&readme), Ok(page));
}
