use std::path::PathBuf;

use super::*;

fn answer(root: &Path, manifest: &str) -> Metadata {
    let json = format!(
        r#"{{"workspace_root":"{root}/{folder}","packages":[{{"name":"p","manifest_path":"{root}/{manifest}","description":null,"targets":[{{"kind":["lib"],"crate_types":["lib"],"name":"p","src_path":"{root}/{folder}/src/lib.rs"}}],"dependencies":[{{"name":"q","kind":null,"path":"{root}/{folder}/q"}},{{"name":"r","kind":null,"path":"{root}/r"}}]}}]}}"#,
        root = root.display(),
        folder = manifest.trim_end_matches("/Cargo.toml"),
    );
    serde_json::from_str(&json).expect("an answer")
}

/// The identity of the files of a test: the same number for the same
/// file. The reader writes no file, also in a test (16a).
fn files(same: &'static [(&'static str, u64)]) -> impl Fn(&Path) -> Option<(u64, u64)> {
    move |path: &Path| {
        let path = path.strip_prefix("/repo").ok()?.to_str()?;
        same.iter()
            .find(|(name, _)| *name == path)
            .map(|(_, inode)| (1, *inode))
    }
}

#[test]
fn an_answer_that_names_another_path_does_not_hold_the_candidate() {
    // cargo drops the byte 0x7F: `a<DEL>b` is `ab` in its answer, and no
    // file `ab/Cargo.toml` is there.
    let root = PathBuf::from("/repo");
    let paths = Paths::new(&root);
    let candidates = vec!["a\u{7f}b/Cargo.toml".to_owned()];
    let mut metadata = answer(&root, "ab/Cargo.toml");
    let same = files(&[("a\u{7f}b/Cargo.toml", 7)]);
    respell(&mut metadata, &root, &paths, &candidates, &same);
    assert!(!holds(&metadata, &paths, &candidates[0]));
    assert!(holds(&metadata, &paths, "ab/Cargo.toml"));
}

#[test]
fn the_same_file_under_another_name_takes_the_spelling_of_the_file_list() {
    // `other` stands for a name that cargo spells in another way.
    let root = PathBuf::from("/repo");
    let paths = Paths::new(&root);
    let candidates = vec!["real/Cargo.toml".to_owned()];
    let mut metadata = answer(&root, "other/Cargo.toml");
    let same = files(&[("real/Cargo.toml", 7), ("other/Cargo.toml", 7)]);
    respell(&mut metadata, &root, &paths, &candidates, &same);
    assert!(holds(&metadata, &paths, "real/Cargo.toml"));
    assert_eq!(metadata.workspace_root, root.join("real"));
    let package = &metadata.packages[0];
    assert_eq!(package.manifest_path, root.join("real/Cargo.toml"));
    assert_eq!(package.targets[0].src_path, root.join("real/src/lib.rs"));
    let dependencies: Vec<_> = package
        .dependencies
        .iter()
        .filter_map(|dependency| dependency.path.clone())
        .collect();
    // A path outside the folder of the package keeps its spelling.
    assert_eq!(dependencies, [root.join("real/q"), root.join("r")]);
}

#[test]
fn another_file_with_the_name_of_the_answer_is_not_the_candidate() {
    // `ab/Cargo.toml` is a candidate of its own, and another file.
    let root = PathBuf::from("/repo");
    let paths = Paths::new(&root);
    let candidates = vec!["a\u{7f}b/Cargo.toml".to_owned(), "ab/Cargo.toml".to_owned()];
    let mut metadata = answer(&root, "ab/Cargo.toml");
    let same = files(&[("a\u{7f}b/Cargo.toml", 7), ("ab/Cargo.toml", 8)]);
    respell(&mut metadata, &root, &paths, &candidates, &same);
    assert!(!holds(&metadata, &paths, &candidates[0]));
    // Another file with no candidate of its name takes no spelling.
    let mut metadata = answer(&root, "other/Cargo.toml");
    let same = files(&[("a\u{7f}b/Cargo.toml", 7), ("other/Cargo.toml", 9)]);
    respell(&mut metadata, &root, &paths, &candidates[..1], &same);
    assert!(!holds(&metadata, &paths, &candidates[0]));
}

#[test]
fn the_identity_of_a_file_is_its_device_and_inode() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    assert!(identity(&here).is_some());
    let other = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/../Cargo.toml");
    assert_eq!(identity(&here), identity(&other));
    assert_eq!(identity(Path::new("/no/such/file")), None);
}
