//! The files that no reader reads (13a, D971): a picture never goes from git
//! to the disk or into the tool, and a changed picture still shows as
//! changed. The proof is not a time: the object of the picture is not in the
//! repository any more, so each read of it fails.

use std::fs;

use ikarita::code_tree::CodeTree;
use ikarita::commands::map_of_tree_with;
use ikarita_core::{CoreMap, file_hash_streamed};
use ikarita_git::Source;

use super::support::{Hist, VERSION, history};

const PICTURES: [&str; 2] = ["assets/one.png", "assets/two.PNG"];

/// The example with two pictures of 2 MB, and a second commit that changes
/// the first one. Gives the first commit.
fn with_pictures() -> (Hist, String) {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    fs::create_dir_all(hist.root().join("assets")).expect("a folder");
    for (path, byte) in PICTURES.iter().zip([1_u8, 2]) {
        fs::write(hist.root().join(path), vec![byte; 2_000_000]).expect("a picture");
    }
    let first = hist.commit("2026-11-02T00:00:00Z");
    fs::write(hist.root().join(PICTURES[0]), vec![3; 2_000_000]).expect("a picture");
    hist.commit("2026-11-03T00:00:00Z");
    (hist, first)
}

/// Takes the content of the pictures of a commit away from the repository.
fn lose(hist: &Hist, commit: &str) {
    for path in PICTURES {
        let blob = hist.rev(&format!("{commit}:{path}"));
        let object = format!("objects/{}/{}", &blob[..2], &blob[2..]);
        // The two commits share a picture.
        let _ = fs::remove_file(hist.common().join(object));
    }
}

fn now(hist: &Hist) -> CoreMap {
    let repository = hist.repository();
    let code = CodeTree::working(&repository);
    let path = std::env::var_os("PATH");
    map_of_tree_with(&code, path, VERSION).expect("a map").0
}

/// The pictures whose content the two maps say is different.
fn different(hist: &Hist, commit: &str) -> Vec<String> {
    let repository = hist.repository();
    let old = history(hist, &repository).old_map(commit).expect("a map");
    let now = now(hist);
    let files = |contents: &[ikarita_core::PartContent]| {
        let files = contents.iter().flat_map(|part| part.files.clone());
        files
            .map(|file| (file.path, file.sha256))
            .collect::<Vec<_>>()
    };
    let old = files(&old.contents);
    let new = files(&now.contents).into_iter();
    new.filter(|file| !old.contains(file))
        .map(|(path, _)| path)
        .collect()
}

#[test]
fn an_export_writes_only_what_a_reader_reads() {
    let (hist, first) = with_pictures();
    let repository = hist.repository();
    let index = hist.common().join("index");
    for source in [Source::Commit(&first), Source::Index(&index)] {
        let code = CodeTree::export(repository.git(), hist.root(), source).expect("an export");
        let size = |path: &String| fs::metadata(code.tree.root.join(path)).map_or(0, |m| m.len());
        let bytes: u64 = code.tree.files.iter().map(size).sum();
        assert!(bytes < 50_000, "{bytes} bytes written");
        for path in PICTURES {
            assert!(code.tree.files.contains(&path.to_owned()), "{path}");
        }
    }
}

#[test]
fn nothing_reads_a_picture_of_a_commit() {
    let (hist, first) = with_pictures();
    lose(&hist, &first);
    lose(&hist, "HEAD");
    let repository = hist.repository();
    let history = history(&hist, &repository);
    history.old_map(&first).expect("the map of the commit");
    history.addresses(&first).expect("its addresses");
    // The page, as the person makes it.
    let mut open = hist
        .repo
        .command(&["open", "--since", &first, "--out", "page.html"]);
    let out = open.output().expect("the tool runs");
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{text}");
    assert!(!text.contains("no change to show"), "{text}");
}

#[test]
fn a_changed_picture_is_changed_and_no_other_one() {
    let (hist, first) = with_pictures();
    assert_eq!(different(&hist, &first), [PICTURES[0]]);
    // Not committed.
    let second = hist.root().join(PICTURES[1]);
    fs::write(&second, vec![4; 2_000_000]).expect("a picture");
    assert_eq!(different(&hist, &first), PICTURES);
    // Back to the bytes of the first commit, not committed: the same.
    fs::write(&second, vec![2; 2_000_000]).expect("a picture");
    fs::write(hist.root().join(PICTURES[0]), vec![1; 2_000_000]).expect("a picture");
    assert_eq!(different(&hist, &first), Vec::<String>::new());
}

#[test]
fn a_picture_in_git_lfs_with_a_new_time_is_not_changed() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    // The commit has the pointer, as Git LFS writes it, and the working
    // folder has the content.
    let content = "a picture";
    fs::create_dir_all(hist.root().join("assets")).expect("a folder");
    let path = hist.root().join(PICTURES[0]);
    fs::write(&path, content).expect("a picture");
    let sum = file_hash_streamed(content.as_bytes()).expect("a hash");
    let pointer = format!(
        "version https://git-lfs.github.com/spec/v1\noid sha256:{sum}\nsize {}\n",
        content.len()
    );
    hist.repo.write(PICTURES[0], &pointer);
    let first = hist.commit("2026-11-02T00:00:00Z");
    fs::write(&path, content).expect("a picture");
    assert_eq!(different(&hist, &first), Vec::<String>::new());
    fs::write(&path, "b picture").expect("a picture");
    assert_eq!(different(&hist, &first), [PICTURES[0]]);
}
