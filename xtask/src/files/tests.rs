use super::{code_files, select};
use crate::test_repo::TestRepo;

#[test]
fn a_path_that_is_not_utf_8_is_a_finding() {
    let raw = vec![
        b"src/main.rs".to_vec(),
        b"src/bad-\xff.rs".to_vec(),
        b"notes/\xfe.txt".to_vec(),
        b"docs/\xff.rs".to_vec(),
    ];
    let (paths, findings) = select(raw);
    assert_eq!(paths, vec!["src/main.rs".to_owned()]);
    assert_eq!(findings.len(), 2, "{findings:?}");
    assert!(findings[0].starts_with("src/bad-"), "{findings:?}");
    assert!(findings[0].contains("not UTF-8"), "{findings:?}");
}

#[test]
fn only_the_files_of_the_code_are_selected() {
    let raw = [
        "src/main.rs",
        "README.md",
        "Cargo.lock",
        "a/package-lock.json",
        "testdata/x.rs",
        "share-service/assets/v/x.js",
        "ci.yml",
    ]
    .iter()
    .map(|path| path.as_bytes().to_vec())
    .collect();
    let (paths, findings) = select(raw);
    assert_eq!(paths, vec!["src/main.rs".to_owned(), "ci.yml".to_owned()]);
    assert!(findings.is_empty());
}

#[test]
fn a_symbolic_link_is_not_read() {
    let repo = TestRepo::new();
    repo.write_lines("big.txt", 700);
    std::os::unix::fs::symlink("big.txt", repo.root().join("link.rs")).expect("make a link");
    repo.write("src/main.rs", "fn main() {}\n");
    repo.track_all();
    let listing = code_files(repo.root(), &repo.env()).expect("the files are listed");
    let paths: Vec<&str> = listing.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, vec!["src/main.rs"]);
}

#[test]
fn a_submodule_is_not_read() {
    let inner = TestRepo::new();
    inner.write("lib.rs", "// a file of another repository\n");
    inner.track_all();
    inner.commit();
    let repo = TestRepo::new();
    repo.write("src/main.rs", "fn main() {}\n");
    repo.track_all();
    // A gitlink: git tracks the folder as one entry with mode 160000.
    let head = inner
        .env()
        .command(inner.root())
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("run git");
    let head = String::from_utf8(head.stdout).expect("a hash");
    std::fs::create_dir_all(repo.root().join("vendor/inner.rs")).expect("make a folder");
    let status = repo
        .env()
        .command(repo.root())
        .args(["update-index", "--add", "--cacheinfo"])
        .arg(format!("160000,{},vendor/inner.rs", head.trim()))
        .status()
        .expect("run git");
    assert!(status.success());
    let listing = code_files(repo.root(), &repo.env()).expect("the files are listed");
    let paths: Vec<&str> = listing.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, vec!["src/main.rs"]);
}
