use std::path::Path;

use super::{channel_of, is_channel};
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
    assert_eq!(channel_of(&app, root), None);
    write(
        root,
        "rust-toolchain.toml",
        "[toolchain]\nchannel = \"1.99.1\"\n",
    );
    assert_eq!(channel_of(&app, root).as_deref(), Some("1.99.1"));
    // The nearest file wins; the legacy file of one line.
    write(root, "a/rust-toolchain", "nightly\n");
    assert_eq!(channel_of(&app, root).as_deref(), Some("nightly"));
    // A legacy file in TOML, with other keys.
    write(
        root,
        "a/rust-toolchain",
        "[toolchain]\ncomponents = [\"rustfmt\"]\nchannel = 'beta' # a comment\n",
    );
    assert_eq!(channel_of(&app, root).as_deref(), Some("beta"));
    // `rust-toolchain` before `rust-toolchain.toml` in one folder, as rustup.
    write(
        root,
        "a/rust-toolchain.toml",
        "[toolchain]\nchannel = \"stable\"\n",
    );
    assert_eq!(channel_of(&app, root).as_deref(), Some("beta"));
    // A file above the root does not count.
    assert_eq!(channel_of(root, &app), None);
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
        assert_eq!(channel_of(root, root), None, "{text}");
    }
    std::fs::remove_file(root.join("rust-toolchain.toml")).expect("removed");
    for text in ["./tc\n", "nightly\nbeta\n", "/opt/tc\n"] {
        write(root, "rust-toolchain", text);
        assert_eq!(channel_of(root, root), None, "{text}");
    }
}
