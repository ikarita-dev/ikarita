//! The tests of `example-fleet` that need no expected file (16b, 03b):
//! the time of a map, and the counts of level 1 and of the parts.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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

/// The longest time of a map of `example-fleet`, the time of `cargo
/// metadata` included (16b).
const LIMIT: Duration = Duration::from_secs(5);

#[test]
fn example_fleet_is_mapped_in_less_than_five_seconds() {
    let copy = harness::tree_of_folder(&repo("example-fleet")).expect("example-fleet can be read");
    let tree = copy.tree.clone();
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let started = Instant::now();
    let runner = LanguageRunner::new(&tree.root).expect("a runner for example-fleet");
    let made = map_tree(&tree, &readers, &runner).expect("example-fleet is mapped");
    let took = started.elapsed();
    assert!(took < LIMIT, "the map of example-fleet took {took:?}");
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
