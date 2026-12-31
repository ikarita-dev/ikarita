//! Code that goes in a circle, for each stack: classes, methods, texts, routes
//! and templates that each need all the others. A reader that goes on each way
//! between them does not end, and the person gets no map. Such code is not
//! rare: in a form, each field can follow the others.

use std::collections::BTreeMap;

use ikarita_core::{DiskFiles, map_tree};
use ikarita_exec::LanguageRunner;
use ikarita_model::Reader;

use super::harness::repo_copy::RepoCopy;
use super::watch;

mod compiled;
mod javascript;
mod php;
mod python;
mod ruby;

/// How many members a circle has. With ten, the ways between them are more
/// than a million.
const SIZE: usize = 10;

type Files = BTreeMap<String, String>;

/// One text for each member, together.
fn each(text: impl Fn(usize) -> String) -> String {
    (0..SIZE).map(text).collect()
}

/// One text for each member but this one, with a text between them.
fn others(own: usize, between: &str, text: impl Fn(usize) -> String) -> String {
    let all = (0..SIZE).filter(|other| *other != own).map(text);
    all.collect::<Vec<_>>().join(between)
}

/// A member after this one in the circle.
fn after(own: usize, steps: usize) -> usize {
    (own + steps) % SIZE
}

fn add(files: &mut Files, path: impl Into<String>, text: impl Into<String>) {
    files.insert(path.into(), text.into());
}

/// Makes the map: it has a part with this text in its data.
fn ends_with(name: &str, files: &Files, holds: &str) {
    let bytes = files
        .iter()
        .map(|(path, text)| (path.clone(), text.clone().into_bytes()));
    let copy = RepoCopy::of(&bytes.collect()).expect("the files");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let runner = LanguageRunner::new(&copy.tree.root).expect("a runner");
    let disk = DiskFiles::new(copy.tree.root.clone());
    let made = watch::ends(name, || {
        map_tree(&copy.tree, &readers, &runner, Some(&disk)).expect("a map")
    });
    let map = made.map.to_json();
    assert!(map.contains(holds), "{name}: the map has no {holds}");
}
