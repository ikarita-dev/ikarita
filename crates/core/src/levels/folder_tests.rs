//! The pictures of the folders (20a, "The boxes and the lines of a folder
//! picture"): the first picture with its folder boxes, the picture of a
//! folder, and the pictures inside an App, the same with and without
//! folders.

use ikarita_model::{FactKind, Place, StableName};

use super::{Band, Level, levels, page_levels};
use crate::tests::maps::MapMaker;

/// `crates/api` (with a module), `crates/core`, `web`, `tools/a`,
/// `tools/b` and a D1 database.
pub(crate) fn folder_shop() -> MapMaker {
    use FactKind::{Binding, CargoDependency, UseLine};
    let at = |maker: MapMaker, name: &str, file: &str| {
        maker.with(name, |part| part.code = Place::file(file))
    };
    let mut maker = MapMaker::new()
        .tops(&[
            "crate:api",
            "crate:core",
            "crate:web",
            "go-module:tools/a",
            "go-module:tools/b",
            "d1:db",
        ])
        .inside("crate:api", &["module:api::routes"]);
    for (name, file) in [
        ("crate:api", "crates/api/src/lib.rs"),
        ("crate:core", "crates/core/src/lib.rs"),
        ("crate:web", "web/src/main.rs"),
        ("go-module:tools/a", "tools/a/go.mod"),
        ("go-module:tools/b", "tools/b/go.mod"),
    ] {
        maker = at(maker, name, file);
    }
    maker
        .uses("crate:api", "crate:core", CargoDependency)
        .uses("module:api::routes", "crate:core", UseLine)
        .uses("crate:web", "crate:api", CargoDependency)
        .uses("crate:api", "d1:db", Binding)
        .uses("module:api::routes", "go-module:tools/a", UseLine)
}

fn level<'a>(all: &'a [Level], open: Option<&str>) -> &'a Level {
    all.iter()
        .find(|level| level.open.as_ref().map(|name| name.as_str()) == open)
        .unwrap_or_else(|| panic!("no level {open:?}"))
}

fn boxes(level: &Level) -> Vec<String> {
    level
        .boxes
        .iter()
        .map(|item| format!("{} {}", item.part, item.band.as_str()))
        .collect()
}

fn lines(level: &Level) -> Vec<String> {
    level
        .lines
        .iter()
        .map(|line| {
            let direct = if line.direct.is_some() { " direct" } else { "" };
            format!("{} -> {} {}{direct}", line.from, line.to, line.inside_count)
        })
        .collect()
}

#[test]
fn the_levels_of_the_page_have_one_level_for_each_folder_in_the_order_of_open() {
    let all = page_levels(&folder_shop().build(), None);
    let opens: Vec<Option<&str>> = all
        .iter()
        .map(|level| level.open.as_ref().map(|name| name.as_str()))
        .collect();
    assert_eq!(
        opens,
        [
            None,
            Some("crate:api"),
            Some("dir:crates"),
            Some("dir:tools")
        ]
    );
}

#[test]
fn the_first_picture_has_the_folders_closed() {
    let all = page_levels(&folder_shop().build(), None);
    let first = level(&all, None);
    assert_eq!(
        boxes(first),
        [
            "crate:web code",
            "d1:db store",
            "dir:crates code",
            "dir:tools code"
        ]
    );
    assert_eq!(
        lines(first),
        [
            "crate:web -> dir:crates 1",
            "dir:crates -> d1:db 1",
            "dir:crates -> dir:tools 1",
        ]
    );
    assert_eq!(first.parts.len(), 4);
    assert_eq!(first.facts.parts, 4);
    assert_eq!(first.facts.no_description, 0);
}

#[test]
fn the_picture_of_a_folder_has_its_items_inside_and_parts_of_level_1_outside() {
    let all = page_levels(&folder_shop().build(), None);
    let crates = level(&all, Some("dir:crates"));
    assert_eq!(
        boxes(crates),
        [
            "crate:api code",
            "crate:core code",
            "crate:web uses-level",
            "d1:db used-by-level",
            "go-module:tools/a used-by-level",
        ]
    );
    assert_eq!(
        lines(crates),
        [
            "crate:api -> crate:core 1 direct",
            "crate:api -> d1:db 0 direct",
            "crate:api -> go-module:tools/a 1",
            "crate:web -> crate:api 0 direct",
        ]
    );
    let tools = level(&all, Some("dir:tools"));
    assert_eq!(
        boxes(tools),
        [
            "crate:api uses-level",
            "go-module:tools/a code",
            "go-module:tools/b code"
        ]
    );
    assert!(tools.boxes.iter().all(|item| item.band != Band::Store));
}

#[test]
fn each_picture_inside_an_app_is_the_same_with_and_without_folders() {
    let map = folder_shop().build();
    let with = page_levels(&map, None);
    for alone in levels(&map, None)
        .iter()
        .filter(|level| level.open.is_some())
    {
        let other = with
            .iter()
            .find(|level| level.open == alone.open)
            .expect("the level");
        // The same boxes, lines, parts and counts; only the path has the
        // folders.
        assert_eq!(
            (&alone.boxes, &alone.lines, &alone.parts, alone.facts),
            (&other.boxes, &other.lines, &other.parts, other.facts)
        );
    }
}

#[test]
fn a_map_with_no_folder_has_the_levels_of_today() {
    let map = crate::tests::maps::shop().build();
    assert_eq!(levels(&map, None), page_levels(&map, None));
}

/// The compared map holds parts in the folders of now (20a).
#[test]
fn a_removed_app_is_on_the_picture_of_the_folder_of_now_that_holds_it() {
    let now = folder_shop().build();
    let before = folder_shop()
        .part("crate:old", None)
        .with("crate:old", |part| {
            part.code = Place::file("crates/old/src/lib.rs");
        })
        .uses("crate:old", "crate:core", FactKind::CargoDependency)
        .build();
    let all = page_levels(&now, Some(&before));
    let crates = level(&all, Some("dir:crates"));
    let old = crates
        .boxes
        .iter()
        .find(|item| item.part.as_str() == "crate:old")
        .expect("the removed box");
    assert!(old.removed);
    assert!(
        level(&all, None)
            .boxes
            .iter()
            .all(|item| item.part.as_str() != "crate:old")
    );
}

#[test]
fn the_path_row_and_the_head_of_each_picture() {
    let map = folder_shop().build();
    let all = page_levels(&map, None);
    let texts = |open: Option<&str>| {
        let picture = level(&all, open).page_picture(&map, "shop");
        let path: Vec<String> = picture.path.iter().map(|item| item.text.clone()).collect();
        (path, picture.head.unwrap_or_default())
    };
    assert_eq!(
        texts(None),
        (vec!["shop".to_owned()], "shop · 4 parts".to_owned())
    );
    assert_eq!(
        texts(Some("dir:crates")),
        (
            vec!["shop".to_owned(), "crates/".to_owned()],
            "crates/ · 2 inside".to_owned()
        )
    );
    assert_eq!(
        texts(Some("crate:api")),
        (
            vec!["shop".to_owned(), "crates/".to_owned(), "api".to_owned()],
            "crate api · 1 inside".to_owned()
        )
    );
    let picture = level(&all, Some("crate:api")).page_picture(&map, "shop");
    let names: Vec<Option<&str>> = picture
        .path
        .iter()
        .map(|item| item.name.as_ref().map(|name| name.as_str()))
        .collect();
    assert_eq!(names, [None, Some("dir:crates"), Some("crate:api")]);
}

#[test]
fn each_outside_box_of_a_page_picture_has_its_label() {
    let map = folder_shop().build();
    for level in page_levels(&map, None) {
        let picture = level.page_picture(&map, "shop");
        let outside: Vec<&StableName> = level
            .boxes
            .iter()
            .filter(|item| item.band.is_outside())
            .map(|item| &item.part)
            .collect();
        let labelled: Vec<&StableName> = picture.outside.iter().map(|(part, _, _)| part).collect();
        let mut sorted = outside.clone();
        sorted.sort();
        assert_eq!(labelled, sorted);
        for (part, label, _) in &picture.outside {
            let found = map.parts.iter().find(|item| &item.name == part);
            assert_eq!(Some(label.as_str()), found.map(|item| item.label.as_str()));
        }
        assert!(level.picture().outside.is_empty());
    }
}
