//! The picture of an open folder (33i): how the work comes in, the rows with
//! their URLs, and only the files outside that the folder uses.

use ikarita_model::{FactKind, Map};

use super::super::Look;
use super::maps::{made, uses};
use super::next::{file, next};
use crate::levels::page_levels;
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::tests::name;

fn placed(map: &Map, before: Option<&Map>, folder: &str) -> LevelPlaces {
    let mut levels = page_levels(map, before).into_iter();
    let level = levels.find(|level| level.open == Some(name(folder)));
    let level = level.expect("the level of the folder");
    places(&level.page_picture(map, "desk"))
}

fn text<'d>(drawn: &'d LevelPlaces, part: &str) -> (Option<Look>, Option<&'d str>) {
    let own = drawn.boxes.iter().find(|item| item.part == name(part));
    let own = own.unwrap_or_else(|| panic!("no box {part}"));
    (own.look, own.text.as_deref())
}

fn word(drawn: &LevelPlaces, from: &str, to: &str) -> Option<String> {
    let mut lines = drawn.lines.iter();
    let line = lines.find(|line| line.from == name(from) && line.to == name(to));
    let line = line.unwrap_or_else(|| panic!("no line {from} -> {to}"));
    assert!(!line.quiet, "{from} -> {to}");
    line.word.as_ref().map(|word| word.text.clone())
}

#[test]
fn each_folder_keeps_the_rules_of_the_places() {
    for count in [1, 12, 200] {
        let map = next(count);
        for folder in ["app", "app/rooms", "components", "db"] {
            let drawn = placed(&map, None, &format!("js-folder:{folder}"));
            let found = problems(&drawn);
            assert_eq!(found, Vec::<String>::new(), "{folder}, {count} folders");
        }
    }
}

#[test]
fn a_folder_of_pages_says_how_a_request_comes_and_what_it_uses() {
    let drawn = placed(&next(1), None, "js-folder:app/rooms");
    assert_eq!(text(&drawn, "js-file:app/rooms/page.tsx").1, Some("/rooms"));
    assert_eq!(
        text(&drawn, "js-file:proxy.ts").1,
        Some("runs before the routes")
    );
    assert_eq!(
        text(&drawn, "js-folder:db"),
        (Some(Look::Frame), Some("1 of 1 used here"))
    );
    for (from, to, expected) in [
        ("js-file:proxy.ts", "js-file:app/rooms/page.tsx", "runs"),
        ("js-file:app/rooms/page.tsx", "js-file:db/rooms.ts", "asks"),
        (
            "js-file:app/rooms/page.tsx",
            "js-file:components/form.tsx",
            "shows",
        ),
        (
            "js-file:components/form.tsx",
            "js-file:app/rooms/actions.ts",
            "requests",
        ),
    ] {
        assert_eq!(word(&drawn, from, to).as_deref(), Some(expected));
    }
}

#[test]
fn a_folder_with_no_url_says_who_uses_it() {
    let few = placed(&next(1), None, "js-folder:db");
    let app = text(&few, "js-folder:app");
    assert_eq!(app, (Some(Look::Frame), Some("2 of 4 use it")));
    // With many files, only their number.
    let many = placed(&next(12), None, "js-folder:db");
    let app = text(&many, "js-folder:app");
    assert_eq!(app, (Some(Look::Small), Some("13 files use it")));
    assert_eq!(
        word(&many, "js-folder:app", "js-file:db/rooms.ts").as_deref(),
        Some("asks")
    );
}

/// The file that a commit removed stays in the picture of the view Change.
#[test]
fn a_removed_file_keeps_its_row_in_the_view_change() {
    let map = next(1);
    let mut old = map.clone();
    old.parts.push(file("app/rooms/old.ts"));
    old.relations.push(uses(
        "js-file:app/rooms/page.tsx",
        "js-file:app/rooms/old.ts",
        FactKind::Import,
        None,
    ));
    let old = made(old.parts, old.relations);
    let drawn = placed(&map, Some(&old), "js-folder:app/rooms");
    let own = name("js-file:app/rooms/old.ts");
    let row = drawn.boxes.iter().find(|item| item.part == own);
    assert!(row.is_some_and(|row| row.removed));
}
