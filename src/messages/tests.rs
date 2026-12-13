//! The texts of the messages of map and check (10d).

use std::io;

use super::{Blocked, map_folder_blocked, system_message, write_failed};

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
}
