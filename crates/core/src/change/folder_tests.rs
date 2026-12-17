//! The marks of the folders (20a, "The change view", D254).

use super::tests::{core, edited, level};
use super::{Mark, page_change};
use crate::levels::folder_tests::folder_shop;

fn mark(data: &super::Change, open: Option<&str>, part: &str) -> Option<Mark> {
    level(data, open)
        .boxes
        .iter()
        .find(|item| item.part.as_str() == part)
        .map(|item| item.mark)
}

fn counts(data: &super::Change, folder: &str) -> Option<(usize, usize, usize)> {
    data.folders
        .iter()
        .find(|item| item.folder.as_str() == folder)
        .map(|item| (item.new, item.changed, item.removed))
}

#[test]
fn a_new_sibling_that_makes_a_folder_does_not_mark_the_old_app_removed() {
    let before = core(folder_shop().without("crate:core").build());
    let now = core(folder_shop().build());
    let data = page_change(&now, &before);
    assert_eq!(mark(&data, None, "dir:crates"), Some(Mark::Changed));
    assert_eq!(
        mark(&data, Some("dir:crates"), "crate:core"),
        Some(Mark::New)
    );
    // It uses the new part, so it may be affected; it is not removed.
    assert_eq!(
        mark(&data, Some("dir:crates"), "crate:api"),
        Some(Mark::MayBeAffected)
    );
    assert!(
        data.levels
            .iter()
            .flat_map(|item| &item.boxes)
            .all(|item| item.mark != Mark::Removed)
    );
    assert_eq!(counts(&data, "dir:crates"), Some((1, 0, 0)));
}

#[test]
fn a_folder_with_only_new_parts_is_new() {
    let before = core(
        folder_shop()
            .without("go-module:tools/a")
            .without("go-module:tools/b")
            .build(),
    );
    let now = core(folder_shop().build());
    let data = page_change(&now, &before);
    assert_eq!(mark(&data, None, "dir:tools"), Some(Mark::New));
    assert_eq!(counts(&data, "dir:tools"), Some((2, 0, 0)));
    assert_eq!(level(&data, None).counts.new, 1);
}

#[test]
fn the_inside_counts_of_a_folder_count_new_changed_and_removed_parts() {
    let before = folder_shop()
        .part("crate:old", None)
        .with("crate:old", |part| {
            part.code = ikarita_model::Place::file("crates/old/src/lib.rs");
        })
        .build();
    let now = edited(core(folder_shop().build()), "crate:core");
    let data = page_change(&now, &core(before));
    assert_eq!(mark(&data, None, "dir:crates"), Some(Mark::Changed));
    assert_eq!(counts(&data, "dir:crates"), Some((0, 1, 1)));
    // A folder with no change has no mark and no counts.
    assert_eq!(mark(&data, None, "dir:tools"), None);
    assert_eq!(counts(&data, "dir:tools"), None);
}

#[test]
fn a_folder_box_that_uses_a_changed_part_may_be_affected() {
    let before = core(folder_shop().build());
    let now = edited(core(folder_shop().build()), "go-module:tools/a");
    let data = page_change(&now, &before);
    assert_eq!(mark(&data, None, "dir:tools"), Some(Mark::Changed));
    assert_eq!(mark(&data, None, "dir:crates"), Some(Mark::MayBeAffected));
}
