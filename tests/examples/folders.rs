//! The folders of the map on each example (20a, "Tests"): each App is in
//! exactly one place, no folder has fewer than 2 items, the first picture
//! is never one folder alone, the same map gives the same folders, and the
//! folders of the examples of 20a, "The first pictures of the examples".

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ikarita_core::{Folders, folders, is_folder, levels, page_levels};
use ikarita_model::{Map, Role};

/// The map data of each example that has `expected/map.json`, by name.
pub fn example_maps() -> BTreeMap<String, Map> {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let mut maps = BTreeMap::new();
    let entries = std::fs::read_dir(&root).expect("the examples folder");
    for entry in entries {
        let entry = entry.expect("an entry");
        let file = entry.path().join("expected/map.json");
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let map = Map::from_json(&text).unwrap_or_else(|error| panic!("{file:?}: {error:?}"));
        maps.insert(entry.file_name().to_string_lossy().into_owned(), map);
    }
    maps
}

/// The problems of the rule of the folders on one map.
fn problems(map: &Map, found: &Folders) -> Vec<String> {
    let mut problems = Vec::new();
    let apps = map
        .parts
        .iter()
        .filter(|part| part.parent.is_none() && part.role == Role::App);
    for app in apps {
        let places = found
            .list
            .iter()
            .filter(|folder| folder.items.contains(&app.name))
            .count();
        let holder = found.holder_of(app).map(|folder| &folder.name);
        let listed = found
            .list
            .iter()
            .find(|folder| folder.items.contains(&app.name))
            .map(|folder| &folder.name);
        if places > 1 || holder != listed {
            problems.push(format!("{} is in {places} folders", app.name));
        }
    }
    for folder in &found.list {
        if folder.items.len() < 2 {
            problems.push(format!("{} has {} items", folder.name, folder.items.len()));
        }
    }
    let top: Vec<_> = found
        .list
        .iter()
        .filter(|folder| folder.holder.is_none())
        .collect();
    let top_apps = map
        .parts
        .iter()
        .filter(|part| part.parent.is_none() && part.role == Role::App)
        .filter(|part| found.holder_of(part).is_none())
        .count();
    if top.len() == 1 && top_apps == 0 {
        problems.push(format!("the first picture is {} alone", top[0].name));
    }
    problems
}

#[test]
fn the_folders_of_each_example_follow_the_rule() {
    let mut broken = Vec::new();
    for (name, map) in example_maps() {
        let found = folders(&map);
        if found != folders(&map) {
            broken.push(format!("{name}: two runs give different folders"));
        }
        for item in found.list.iter().flat_map(|folder| &folder.items) {
            if !is_folder(item) && !map.parts.iter().any(|part| &part.name == item) {
                broken.push(format!("{name}: {item} is not a part"));
            }
        }
        broken.extend(
            problems(&map, &found)
                .into_iter()
                .map(|problem| format!("{name}: {problem}")),
        );
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn the_folders_of_the_examples_of_20a() {
    let maps = example_maps();
    let summary = |name: &str| -> Vec<String> {
        folders(&maps[name])
            .list
            .iter()
            .map(|folder| format!("{} {}", folder.label, folder.items.len()))
            .collect()
    };
    assert_eq!(summary("example-shop"), ["crates/ 6"]);
    assert_eq!(summary("example-fleet"), ["crates/ 24", "tools/ 2"]);
    assert_eq!(summary("rust-workspace"), ["crates/ 4"]);
    assert_eq!(summary("mixed-binding-join"), ["crates/ 3", "workers/ 2"]);
    assert_eq!(summary("js-package-names"), ["packages/ 3"]);
    assert_eq!(summary("mixed-worker-website-cases"), ["mono/apps/ 2"]);
    assert_eq!(summary("committed-map-names"), ["crates/ 2", "tools/ 3"]);
    for none in [
        "places-wide-rank",
        "js-workspace",
        "rust-one-crate",
        "go-root-module",
    ] {
        assert!(summary(none).is_empty(), "{none}");
    }
}

/// The boxes of the first picture of the page, as "label" or the name of a
/// part, and its lines as "from -> to".
fn first_picture(map: &Map) -> (Vec<String>, Vec<String>) {
    let all = page_levels(map, None);
    let first = &all[0];
    assert!(first.open.is_none());
    let boxes = first
        .boxes
        .iter()
        .map(|item| item.part.to_string())
        .collect();
    let lines = first
        .lines
        .iter()
        .map(|line| format!("{} -> {}", line.from, line.to))
        .collect();
    (boxes, lines)
}

#[test]
fn the_first_pictures_of_the_examples_of_20a() {
    let maps = example_maps();
    let (boxes, lines) = first_picture(&maps["example-shop"]);
    assert_eq!(
        boxes,
        [
            "d1:shop-production",
            "dir:crates",
            "go-module:tools/sync",
            "r2:shop-files"
        ]
    );
    assert_eq!(
        lines,
        [
            "dir:crates -> d1:shop-production",
            "dir:crates -> r2:shop-files"
        ]
    );
    let (boxes, lines) = first_picture(&maps["example-fleet"]);
    assert_eq!(boxes.len(), 7);
    assert_eq!(lines.len(), 5);
    assert!(lines.iter().all(|line| line.starts_with("dir:crates -> ")));
    // `rusqlite` gives a SQLite database (21a).
    let (boxes, lines) = first_picture(&maps["rust-workspace"]);
    assert_eq!(boxes, ["crate:shop-util", "database:sqlite", "dir:crates"]);
    assert_eq!(
        lines,
        [
            "dir:crates -> crate:shop-util",
            "dir:crates -> database:sqlite"
        ]
    );
    let (boxes, lines) = first_picture(&maps["mixed-binding-join"]);
    assert_eq!(boxes.len(), 4);
    assert_eq!(lines.len(), 5);
    assert!(lines.contains(&"dir:workers -> dir:crates".to_owned()));
    let (boxes, lines) = first_picture(&maps["js-package-names"]);
    assert_eq!(boxes.len(), 2);
    assert_eq!(lines.len(), 1);
    assert_eq!(
        first_picture(&maps["mixed-worker-website-cases"]).0.len(),
        14
    );
    assert_eq!(first_picture(&maps["committed-map-names"]).0.len(), 8);
    for same in ["places-wide-rank", "js-one-package", "rust-one-crate"] {
        let today = levels(&maps[same], None);
        assert_eq!(page_levels(&maps[same], None), today, "{same}");
    }
}

#[test]
fn each_picture_inside_an_app_of_each_example_is_the_same_with_folders() {
    let mut broken = Vec::new();
    for (name, map) in example_maps() {
        let with = page_levels(&map, None);
        for alone in levels(&map, None)
            .iter()
            .filter(|level| level.open.is_some())
        {
            let other = with.iter().find(|level| level.open == alone.open);
            // The page has the frames of an App with a request (33b).
            if other.is_some_and(|other| other.request.is_some()) {
                continue;
            }
            let same = other.is_some_and(|other| {
                (&alone.boxes, &alone.lines, &alone.parts, alone.facts)
                    == (&other.boxes, &other.lines, &other.parts, other.facts)
            });
            if !same {
                broken.push(format!("{name}: {:?}", alone.open));
            }
        }
        // Each folder has its picture, after the first picture.
        for folder in folders(&map).list {
            if !with
                .iter()
                .any(|level| level.open.as_ref() == Some(&folder.name))
            {
                broken.push(format!("{name}: no picture of {}", folder.name));
            }
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn the_reference_impact_walk_covers_the_folder_pictures() {
    let maps = example_maps();
    let all = page_levels(&maps["example-shop"], None);
    let walks = ikarita_core::impact::impact(&all);
    let first = walks
        .iter()
        .find(|walk| walk.open.is_none())
        .expect("level 1");
    let crates = first
        .selected
        .iter()
        .find(|impact| impact.part.as_str() == "dir:crates")
        .expect("the folder box");
    assert_eq!(crates.boxes.len(), 2);
    let folder = walks
        .iter()
        .find(|walk| {
            walk.open
                .as_ref()
                .is_some_and(|open| open.as_str() == "dir:crates")
        })
        .expect("the folder picture");
    assert!(
        folder
            .selected
            .iter()
            .any(|impact| impact.part.as_str() == "dir:crates" && !impact.boxes.is_empty())
    );
}
