//! The rule of the folders on each case of 20a, "The cases".

use ikarita_model::{Map, Place};

use super::{Folders, folders, part_folder};
use crate::tests::maps::MapMaker;

/// A map with parts of level 1 at the paths of their root files: `crate:x`
/// at `<folder>/src/lib.rs`, `go-module:<folder>` at `<folder>/go.mod`.
fn map(parts: &[(&str, &str)]) -> Map {
    parts
        .iter()
        .fold(MapMaker::new(), |maker, &(name, file)| {
            maker.part(name, None).with(name, |part| {
                part.code = if part.role.is_code() {
                    Place::file(file)
                } else {
                    Place::line(file, 1)
                };
            })
        })
        .build()
}

/// The folders as "label: items", by name.
fn summary(folders: &Folders) -> Vec<String> {
    folders
        .list
        .iter()
        .map(|folder| {
            let items: Vec<&str> = folder.items.iter().map(|item| item.as_str()).collect();
            let holder = folder.holder.as_ref().map_or("top", |name| name.as_str());
            format!(
                "{} ({}, in {holder}): {}",
                folder.name,
                folder.label,
                items.join(", ")
            )
        })
        .collect()
}

fn crates(names: &[&str]) -> Vec<(String, String)> {
    names
        .iter()
        .map(|name| {
            (
                format!("crate:{}", name.rsplit('/').next().unwrap_or(name)),
                format!("{name}/src/lib.rs"),
            )
        })
        .collect()
}

fn map_of(list: &[(String, String)]) -> Map {
    let pairs: Vec<(&str, &str)> = list
        .iter()
        .map(|(name, file)| (name.as_str(), file.as_str()))
        .collect();
    map(&pairs)
}

#[test]
fn a_folder_with_two_crates_is_a_box_next_to_a_go_module_and_the_stores() {
    let mut list = crates(&["crates/api", "crates/core"]);
    list.push(("go-module:tools/sync".into(), "tools/sync/go.mod".into()));
    list.push(("d1:shop".into(), "crates/api/wrangler.toml".into()));
    let found = folders(&map_of(&list));
    assert_eq!(
        summary(&found),
        ["dir:crates (crates/, in top): crate:api, crate:core"]
    );
}

#[test]
fn a_folder_with_one_crate_is_no_box() {
    let mut list = crates(&["crates/core"]);
    list.push(("go-module:tools/sync".into(), "tools/sync/go.mod".into()));
    assert_eq!(summary(&folders(&map_of(&list))), Vec::<String>::new());
}

#[test]
fn three_apps_in_three_folders_give_no_box() {
    let list = crates(&["apps/web", "packages/money", "tools/report"]);
    assert!(folders(&map_of(&list)).list.is_empty());
}

#[test]
fn a_chain_of_folders_with_one_folder_each_is_one_box() {
    let mut list = crates(&["mono/apps/a", "mono/apps/b"]);
    list.extend(crates(&["web", "site"]));
    assert_eq!(
        summary(&folders(&map_of(&list))),
        ["dir:mono/apps (mono/apps/, in top): crate:a, crate:b"]
    );
}

#[test]
fn the_first_picture_is_never_one_folder_alone() {
    let list = crates(&["crates/a", "crates/b", "crates/c"]);
    assert!(folders(&map_of(&list)).list.is_empty());
    // The other parts of level 1 do not count.
    let mut list = list;
    list.push(("d1:shop".into(), "crates/a/wrangler.toml".into()));
    assert!(folders(&map_of(&list)).list.is_empty());
}

#[test]
fn a_root_crate_and_crates_give_the_root_crate_and_a_folder() {
    let mut list = vec![("crate:shop-util".to_owned(), "src/lib.rs".to_owned())];
    list.extend(crates(&["crates/a", "crates/b"]));
    assert_eq!(
        summary(&folders(&map_of(&list))),
        ["dir:crates (crates/, in top): crate:a, crate:b"]
    );
}

#[test]
fn a_folder_that_is_the_folder_of_an_app_is_no_candidate() {
    // `crates/a` is the folder of an App: `crates/a/b` and `crates/a/c`
    // stay in the picture of `crates/`.
    let list = crates(&["crates/a", "crates/a/b", "crates/a/c", "web"]);
    assert_eq!(
        summary(&folders(&map_of(&list))),
        ["dir:crates (crates/, in top): crate:a, crate:b, crate:c"]
    );
}

#[test]
fn folders_inside_folders_have_their_holder_and_a_label_from_it() {
    let list = crates(&["crates/a", "crates/b", "crates/x/c", "crates/x/d", "web"]);
    assert_eq!(
        summary(&folders(&map_of(&list))),
        [
            "dir:crates (crates/, in top): crate:a, crate:b, dir:crates/x",
            "dir:crates/x (x/, in dir:crates): crate:c, crate:d",
        ]
    );
}

#[test]
fn a_go_module_in_a_folder_counts_by_its_own_folder() {
    let list: Vec<(String, String)> = vec![
        ("go-module:tools/sync".into(), "tools/sync/go.mod".into()),
        (
            "go-module:tools/report".into(),
            "tools/report/go.mod".into(),
        ),
        ("crate:web".into(), "web/src/lib.rs".into()),
    ];
    assert_eq!(
        summary(&folders(&map_of(&list))),
        ["dir:tools (tools/, in top): go-module:tools/report, go-module:tools/sync"]
    );
}

#[test]
fn one_app_or_no_folder_gives_no_folder() {
    assert!(folders(&map_of(&crates(&["crates/a"]))).list.is_empty());
    let list = vec![
        ("crate:a".to_owned(), "src/lib.rs".to_owned()),
        ("go-module:.".to_owned(), "go.mod".to_owned()),
    ];
    assert!(folders(&map_of(&list)).list.is_empty());
}

#[test]
fn the_holder_of_a_part_of_a_compared_map_is_the_deepest_folder_of_now() {
    let list = crates(&["crates/a", "crates/b", "web"]);
    let now = folders(&map_of(&list));
    let before = map_of(&crates(&["crates/old", "web", "tools/x"]));
    let holder = |name: &str| {
        let part = before
            .parts
            .iter()
            .find(|part| part.name.as_str() == name)
            .expect("a part");
        now.holder_of(part).map(|folder| folder.name.to_string())
    };
    assert_eq!(holder("crate:old").as_deref(), Some("dir:crates"));
    assert_eq!(holder("crate:web"), None);
    assert_eq!(holder("crate:x"), None);
}

#[test]
fn the_folder_of_a_part_follows_the_tree() {
    let list = vec![
        ("crate:a".to_owned(), "crates/a/src/bin/main.rs".to_owned()),
        ("crate:b".to_owned(), "crates/b/lib.rs".to_owned()),
        (
            "go-module:tools/sync".to_owned(),
            "tools/sync/go.mod".to_owned(),
        ),
        ("crate:root".to_owned(), "src/main.rs".to_owned()),
    ];
    let made = map_of(&list);
    let folder = |name: &str| {
        let part = made
            .parts
            .iter()
            .find(|part| part.name.as_str() == name)
            .expect("a part");
        part_folder(part).join("/")
    };
    assert_eq!(folder("crate:a"), "crates/a");
    assert_eq!(folder("crate:b"), "crates/b");
    assert_eq!(folder("go-module:tools/sync"), "tools/sync");
    assert_eq!(folder("crate:root"), "");
}

#[test]
fn the_same_map_gives_the_same_folders() {
    let list = crates(&["crates/a", "crates/b", "crates/x/c", "crates/x/d", "web"]);
    assert_eq!(folders(&map_of(&list)), folders(&map_of(&list)));
}
