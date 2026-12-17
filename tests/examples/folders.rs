//! The folders of the map on each example (20a, "Tests"): each App is in
//! exactly one place, no folder has fewer than 2 items, the first picture
//! is never one folder alone, the same map gives the same folders, and the
//! folders of the examples of 20a, "The first pictures of the examples".

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ikarita_core::{Folders, folders, is_folder};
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
