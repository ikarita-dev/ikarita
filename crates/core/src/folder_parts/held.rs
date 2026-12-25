//! The static folder of a program that names its files one by one (28a, D717): `include_bytes!("../assets/static/app.js")`, often in a file that a build writes. Only a browser reads a script or a style, so the folder is for the browser.

use std::collections::{BTreeSet, HashSet};

use ikarita_model::{ServedFact, is_browser_file};

use super::{code_folders, folder, is_static, upward};
use crate::run::ReaderFacts;
use crate::served::folder_of;

/// Adds the folder of each script and style that the code reads by its
/// fixed path to the folders that the code serves.
pub(super) fn add_held(all: &mut [ReaderFacts], files: &[String]) {
    let is_held = |path: &str| is_browser_file(path);
    let mut reads = all.iter().flat_map(|facts| &facts.facts.reads);
    if !reads.any(|read| is_held(&read.path)) {
        return;
    }
    let listed: HashSet<&str> = files.iter().map(String::as_str).collect();
    let code = code_folders(all);
    let parts = all.iter().flat_map(|facts| &facts.facts.parts);
    let statics: HashSet<&str> = parts.filter(|part| is_static(part)).map(folder).collect();
    let mut found: Vec<(usize, ServedFact)> = Vec::new();
    let mut done: BTreeSet<(&str, &str)> = BTreeSet::new();
    for (at, facts) in all.iter().enumerate() {
        for read in &facts.facts.reads {
            let path = read.path.as_str();
            if read.open || !is_held(path) || !listed.contains(path) {
                continue;
            }
            // The first folder from the root that holds no code, as for a
            // content folder.
            let own = upward(folder_of(path));
            let Some(to) = own.take_while(|up| !code.contains(up)).last() else {
                continue;
            };
            let is_static = upward(to).any(|up| statics.contains(up));
            if !is_static && done.insert((&read.place.path, to)) {
                found.push((
                    at,
                    ServedFact {
                        from_path: read.place.path.clone(),
                        to_path: to.to_owned(),
                        place: read.place.clone(),
                        name: to.to_owned(),
                        served_at: None,
                    },
                ));
            }
        }
    }
    for (at, fact) in found {
        all[at].facts.served.push(fact);
    }
}
