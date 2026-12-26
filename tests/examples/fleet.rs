//! The tests of `example-fleet` that need no expected file (03b): the
//! counts of level 1 and of the parts. The time of `ikarita map
//! --dry-run` on it is a test of the commands (16b,
//! `tests/commands/fleet.rs`).

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use ikarita_core::map_tree;
use ikarita_exec::LanguageRunner;
use ikarita_model::Reader;

use super::harness;

/// The folder `repo/` of an example.
fn repo(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/examples")
        .join(name)
        .join("repo")
}

#[test]
fn example_fleet_has_31_top_parts_and_140_relations_of_level_1() {
    let copy = harness::tree_of_folder(&repo("example-fleet")).expect("example-fleet can be read");
    let tree = copy.tree.clone();
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let runner = LanguageRunner::new(&tree.root).expect("a runner for example-fleet");
    let made = map_tree(&tree, &readers, &runner, None).expect("example-fleet is mapped");
    let map = made.map;
    assert_eq!(map.parts.len(), 154);
    let parents: HashMap<String, Option<String>> = map
        .parts
        .iter()
        .map(|part| {
            let parent = part.parent.as_ref().map(ToString::to_string);
            (part.name.to_string(), parent)
        })
        .collect();
    let top = |name: &str| {
        let mut at = name.to_owned();
        while let Some(Some(parent)) = parents.get(&at) {
            at.clone_from(parent);
        }
        at
    };
    let level: BTreeSet<(String, String)> = map
        .relations
        .iter()
        .map(|relation| (top(relation.from.as_str()), top(relation.to.as_str())))
        .filter(|(from, to)| from != to)
        .collect();
    let tops = parents.values().filter(|parent| parent.is_none()).count();
    assert_eq!((tops, level.len()), (31, 140));
}
