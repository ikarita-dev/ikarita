//! The pictures of the folders of a Rust app (33i, "Rust"), in two examples:
//! one crate with many folders that use each other, and one that uses more
//! crates than a picture has room for.

use std::path::Path;

use ikarita::snapshot::Views;
use ikarita_core::{Item, Level, LevelPlaces, Look, PartTree};
use ikarita_model::Reader;

use super::harness::map_of;

/// The levels of an example, with their places.
pub(super) fn pictures(name: &str) -> Vec<(Level, LevelPlaces)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let now = map_of(&folder.join(name).join("repo"), &readers).expect("a map");
    let views = Views::of(&now, None, &[]);
    let places = views.places(&now, name, &PartTree::default());
    views.levels.into_iter().zip(places).collect()
}

pub(super) fn of<'l>(all: &'l [(Level, LevelPlaces)], open: &str) -> &'l (Level, LevelPlaces) {
    let mut all = all.iter();
    let found = all.find(|(level, _)| level.open.as_ref().is_some_and(|own| own.as_str() == open));
    found.expect("the level")
}

pub(super) fn head(places: &LevelPlaces) -> &str {
    places.head.as_ref().map_or("", |head| head.text.as_str())
}

pub(super) fn rows(items: &[Item]) -> Vec<String> {
    let row = |item: &Item| format!("{} | {}", item.name, item.text.as_deref().unwrap_or(""));
    items.iter().map(row).collect()
}

#[test]
fn many_folders_that_use_one_are_one_row_and_one_line_each() {
    let all = pictures("rust-request-modules");
    let (level, places) = of(&all, "module:bike-club::auth");
    let inside = level.request.as_ref().and_then(|own| own.inside.as_ref());
    let inside = inside.expect("the sides");
    let left = rows(&inside.left);
    assert_eq!(left.len(), 11, "{left:?}");
    assert_eq!(left[0], "lib.rs | 12 URLs in 11 files");
    assert!(
        left[1..]
            .iter()
            .all(|row| row.ends_with("/ | 3 files use it"))
    );
    let callers = || inside.left[1..].iter().map(|item| &item.part);
    for caller in callers() {
        let own = places
            .lines
            .iter()
            .filter(|line| line.from == *caller && !line.quiet);
        assert_eq!(own.count(), 1, "{caller:?}");
    }
    // The box of the database says how many tables: the head says none.
    assert_eq!(head(places), "module auth · 2 URLs · 4 inside");
    // Two branches of the code register `/api/codes`.
    let request = level.request.as_ref().expect("the rows");
    assert_eq!(rows(&request.items)[0], "http.rs | /api/codes +1");
    // Few folders beside it: each one shows its files.
    let (level, _) = of(&all, "module:bike-club::admin");
    let inside = level.request.as_ref().and_then(|own| own.inside.as_ref());
    let right = &inside.expect("the sides").right;
    assert!(right.iter().all(|item| item.look == Look::Frame));
}

#[test]
fn a_folder_that_uses_many_crates_has_one_box_for_them() {
    let all = pictures("rust-request-crates");
    let (level, places) = of(&all, "module:parcel-desk::desk");
    let inside = level.request.as_ref().and_then(|own| own.inside.as_ref());
    let right = rows(&inside.expect("the sides").right);
    assert_eq!(
        right,
        [
            "post.rs | asks RabbitMQ",
            "crates/ | 9 crates used here",
            "error/ | has 2 files"
        ]
    );
    // `utoipa-axum` has a route that the reader does not read.
    assert_eq!(
        head(places),
        "module desk · 1 URL, some can be missing · 2 inside"
    );
}

#[test]
fn the_folder_of_the_errors_asks_no_service_in_the_first_picture() {
    let all = pictures("rust-request-crates");
    let (level, _) = of(&all, "crate:parcel-desk");
    let flow = level.flow.as_ref().expect("the first picture");
    let of = |name: &str| flow.boxes.iter().find(|own| own.name == name).expect(name);
    assert!(!of("error/").calls);
    assert!(of("post.rs").calls);
}
