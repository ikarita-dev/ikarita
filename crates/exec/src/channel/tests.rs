use std::collections::BTreeSet;
use std::path::Path;

use super::{LARGEST, Tree, channel_of, is_channel};
use crate::support::TempDir;

#[test]
fn a_channel_has_the_form_of_a_rustup_channel_name() {
    for good in [
        "stable",
        "beta",
        "nightly",
        "1.99",
        "1.99.1",
        "nightly-2026-01-02",
        "1.99.1-aarch64-apple-darwin",
        "nightly-2026-01-02-x86_64-unknown-linux-gnu",
        "stable-x86_64-pc-windows-msvc",
    ] {
        assert!(is_channel(good), "{good}");
    }
    let long = format!("stable-{}", "a".repeat(100));
    for bad in [
        "",
        "Stable",
        "no-such-toolchain-0.0",
        "1",
        "1.2.3.4",
        "./tc",
        "/opt/tc",
        "..\\tc",
        "stable-",
        "stable-x86.64",
        "1.99 ",
        long.as_str(),
    ] {
        assert!(!is_channel(bad), "{bad}");
    }
}

/// The channel for the folder, with each toolchain file under the root in
/// the file list of the tree.
fn of(folder: &Path, root: &Path) -> Option<String> {
    let files = ["", "a/", "a/app/"]
        .iter()
        .flat_map(|at| {
            [
                format!("{at}rust-toolchain"),
                format!("{at}rust-toolchain.toml"),
            ]
        })
        .filter(|file| std::fs::symlink_metadata(root.join(file)).is_ok())
        .collect();
    listed(folder, root, &files)
}

fn listed(folder: &Path, root: &Path, files: &BTreeSet<String>) -> Option<String> {
    let resolved = root.canonicalize().expect("a root");
    let tree = Tree {
        root,
        resolved: &resolved,
        files,
    };
    channel_of(folder, &tree)
}

fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().expect("a parent")).expect("a folder");
    std::fs::write(full, text).expect("a file");
}

#[test]
fn the_channel_comes_from_the_nearest_toolchain_file_up_to_the_root() {
    let tree = TempDir::new();
    let root = tree.path();
    let app = root.join("a/app");
    std::fs::create_dir_all(&app).expect("a folder");
    assert_eq!(of(&app, root), None);
    write(
        root,
        "rust-toolchain.toml",
        "[toolchain]\nchannel = \"1.99.1\"\n",
    );
    assert_eq!(of(&app, root).as_deref(), Some("1.99.1"));
    // The nearest file wins; the legacy file of one line.
    write(root, "a/rust-toolchain", "nightly\n");
    assert_eq!(of(&app, root).as_deref(), Some("nightly"));
    // A legacy file in TOML, with other keys.
    write(
        root,
        "a/rust-toolchain",
        "[toolchain]\ncomponents = [\"rustfmt\"]\nchannel = 'beta' # a comment\n",
    );
    assert_eq!(of(&app, root).as_deref(), Some("beta"));
    // `rust-toolchain` before `rust-toolchain.toml` in one folder, as rustup.
    write(
        root,
        "a/rust-toolchain.toml",
        "[toolchain]\nchannel = \"stable\"\n",
    );
    assert_eq!(of(&app, root).as_deref(), Some("beta"));
    // A file above the root does not count.
    assert_eq!(of(root, &app), None);
}

#[test]
fn a_path_or_a_bad_value_gives_no_channel() {
    let tree = TempDir::new();
    let root = tree.path();
    for text in [
        "[toolchain]\npath = \"/opt/tc\"\n",
        "[toolchain]\nchannel = \"nightly\"\npath = \"./tc\"\n",
        "[toolchain]\nchannel = \"../tc\"\n",
        "[toolchain]\nchannel = \"no-such-toolchain-0.0\"\n",
        "[other]\nchannel = \"nightly\"\n",
        "channel = \"nightly\"\n",
    ] {
        write(root, "rust-toolchain.toml", text);
        assert_eq!(of(root, root), None, "{text}");
    }
    std::fs::remove_file(root.join("rust-toolchain.toml")).expect("removed");
    for text in ["./tc\n", "nightly\nbeta\n", "/opt/tc\n"] {
        write(root, "rust-toolchain", text);
        assert_eq!(of(root, root), None, "{text}");
    }
}

#[test]
fn a_file_out_of_the_file_list_gives_no_channel() {
    let tree = TempDir::new();
    let root = tree.path();
    write(
        root,
        "rust-toolchain.toml",
        "[toolchain]\nchannel = \"beta\"\n",
    );
    assert_eq!(listed(root, root, &BTreeSet::new()), None);
    let files = BTreeSet::from(["rust-toolchain.toml".to_owned()]);
    assert_eq!(listed(root, root, &files).as_deref(), Some("beta"));
}

/// The file is in the file list, as a defect of the list or a change of
/// the folder after the list: the runner still reads it safely.
fn listed_toolchain(root: &Path) -> Option<String> {
    let files = BTreeSet::from(["rust-toolchain".to_owned()]);
    listed(root, root, &files)
}

#[test]
fn a_symbolic_link_gives_no_channel() {
    let tree = TempDir::new();
    let root = tree.path();
    // A link to a file that never ends.
    std::os::unix::fs::symlink("/dev/zero", root.join("rust-toolchain")).expect("a link");
    assert_eq!(listed_toolchain(root), None);
    // A link to a file outside the repository.
    let outside = TempDir::new();
    write(outside.path(), "rust-toolchain", "nightly\n");
    std::fs::remove_file(root.join("rust-toolchain")).expect("removed");
    std::os::unix::fs::symlink(
        outside.path().join("rust-toolchain"),
        root.join("rust-toolchain"),
    )
    .expect("a link");
    assert_eq!(listed_toolchain(root), None);
}

#[test]
fn a_folder_that_leaves_the_root_ends_the_search() {
    let tree = TempDir::new();
    let root = tree.path();
    let outside = TempDir::new();
    write(outside.path(), "rust-toolchain", "nightly\n");
    std::os::unix::fs::symlink(outside.path(), root.join("a")).expect("a link");
    let files = BTreeSet::from(["a/rust-toolchain".to_owned()]);
    assert_eq!(listed(&root.join("a"), root, &files), None);
}

#[test]
fn a_fifo_gives_no_channel_and_does_not_block() {
    let tree = TempDir::new();
    let root = tree.path();
    let fifo = root.join("rust-toolchain");
    let made = std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a FIFO");
    assert_eq!(listed_toolchain(root), None);
}

#[test]
fn a_file_larger_than_the_limit_gives_no_channel() {
    let tree = TempDir::new();
    let root = tree.path();
    let padding = usize::try_from(LARGEST).expect("a size");
    let at_limit = format!("nightly\n{}", " ".repeat(padding - 8));
    write(root, "rust-toolchain", &at_limit);
    assert_eq!(listed_toolchain(root).as_deref(), Some("nightly"));
    write(root, "rust-toolchain", &format!("{at_limit} "));
    assert_eq!(listed_toolchain(root), None);
}
