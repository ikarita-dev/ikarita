//! The texts of the messages of map and check (10d).

use std::io;

use super::{
    Blocked, map_folder_blocked, system_message, tool_older, version_unreadable, write_failed,
};
use crate::version::KeyLine;

#[test]
fn the_message_of_the_system_has_no_number() {
    let error = io::Error::from_raw_os_error(13);
    assert_eq!(system_message(&error), "Permission denied");
    let other = io::Error::other("a text (os error) here");
    assert_eq!(system_message(&other), "a text (os error) here");
    assert_eq!(
        write_failed("docs/ikarita/README.md", &error).message,
        "docs/ikarita/README.md cannot be written (Permission denied). Check the free space, the folder and its permissions, then run the command again."
    );
}

#[test]
fn each_text_of_a_blocked_folder() {
    let text = |blocked: Blocked| map_folder_blocked(&blocked).message;
    assert_eq!(
        text(Blocked::NotAFolder("docs/ikarita".to_owned())),
        "docs/ikarita is not a folder. Move it away, then run \"ikarita map\" again."
    );
    assert_eq!(
        text(Blocked::Link("docs".to_owned())),
        "docs is a symbolic link. Move it away, then run \"ikarita map\" again."
    );
    assert_eq!(
        text(Blocked::LinkFolder("docs/ikarita/crate".to_owned())),
        "docs/ikarita/crate is a symbolic link, and the map needs a folder there. Move it out of docs/ikarita/, then run \"ikarita map\" again."
    );
    assert_eq!(
        text(Blocked::Foreign("docs/ikarita/README.md".to_owned())),
        "docs/ikarita/README.md was not made by ikarita, and the map needs this path. Move it out of docs/ikarita/, then run \"ikarita map\" again."
    );
    assert_eq!(
        text(Blocked::Folder("docs/ikarita/crate/a.md".to_owned())),
        "docs/ikarita/crate/a.md is a folder, and the map needs this path for a page. Move it out of docs/ikarita/, then run \"ikarita map\" again."
    );
    assert_eq!(
        text(Blocked::File("docs/ikarita/crate".to_owned())),
        "docs/ikarita/crate is a file, and the map needs a folder there. Move it out of docs/ikarita/, then run \"ikarita map\" again."
    );
    assert_eq!(
        text(Blocked::Repository("docs".to_owned())),
        "docs is another git repository (a submodule or a nested repository), and the map of this repository cannot be committed there. Move it away (with \"git mv\" for a submodule), then run \"ikarita map\" again."
    );
    assert_eq!(
        text(Blocked::RepositoryInside("docs/ikarita/crate".to_owned())),
        "docs/ikarita/crate is another git repository (a submodule or a nested repository), and ikarita writes no file in it. Move it out of docs/ikarita/ (with \"git mv\" for a submodule), then run \"ikarita map\" again."
    );
}

#[test]
fn the_text_of_a_version_that_cannot_be_read() {
    let line = |number: usize, line: &str| KeyLine {
        number,
        line: line.to_owned(),
    };
    let readme = "docs/ikarita/README.md";
    let error = version_unreadable(readme, &[line(4, "x-ikarita-version: '0.1.0'")]);
    assert_eq!(error.code, "version-unreadable");
    assert_eq!(
        error.message,
        "the version in docs/ikarita/README.md cannot be read exactly: line 4 is x-ikarita-version: '0.1.0'. Write it as one line x-ikarita-version: \"<version>\", with double quotes and nothing else on the line, then run the command again."
    );
    assert!(error.details.is_empty());
    let two = version_unreadable(
        readme,
        &[
            line(4, "x-ikarita-version: \"0.0.1\""),
            line(5, "x-ikarita-version: \"9.9.9\"\u{1b}[31m"),
        ],
    );
    assert!(
        two.message.starts_with(
            "the version in docs/ikarita/README.md cannot be read exactly: line 4 is x-ikarita-version: \"0.0.1\" and line 5 is x-ikarita-version: \"9.9.9\"\\u{1b}[31m. Write it"
        ),
        "{}",
        two.message
    );
}

/// `tool-older` (10d): a map version with a pre-release part gives the
/// exact version to install, because `cargo install` with no `--version`
/// never installs a pre-release (D157).
#[test]
fn the_repair_of_tool_older() {
    assert_eq!(
        tool_older("0.3.0", "0.2.1").message,
        "the map was made by ikarita 0.3.0, and this is ikarita 0.2.1. Install ikarita 0.3.0 or later: cargo install ikarita --locked"
    );
    assert_eq!(
        tool_older("0.1.0-alpha.2", "0.1.0-alpha.1").message,
        "the map was made by ikarita 0.1.0-alpha.2, and this is ikarita 0.1.0-alpha.1. Install ikarita 0.1.0-alpha.2 or later: cargo install ikarita --locked --version 0.1.0-alpha.2"
    );
    // A build part alone is not a pre-release, and the repair names the
    // version without it.
    assert_eq!(
        tool_older("0.3.0+other", "0.2.1").message,
        "the map was made by ikarita 0.3.0+other, and this is ikarita 0.2.1. Install ikarita 0.3.0 or later: cargo install ikarita --locked"
    );
    // The map of a build from source says so (D161).
    assert_eq!(
        tool_older("0.3.0-rc.1+source", "0.2.1").message,
        "the map was made by ikarita 0.3.0-rc.1+source, a build from source that crates.io can lack, and this is ikarita 0.2.1. Install ikarita 0.3.0-rc.1 or later: cargo install ikarita --locked --version 0.3.0-rc.1"
    );
    // A version that does not parse has no pre-release part.
    assert_eq!(
        tool_older("0.1.0-", "0.1.0").message,
        "the map was made by ikarita 0.1.0-, and this is ikarita 0.1.0. Install ikarita 0.1.0- or later: cargo install ikarita --locked"
    );
}
