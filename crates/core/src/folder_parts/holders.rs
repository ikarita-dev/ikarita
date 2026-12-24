//! The facts of a folder of templates or of settings that holds only other
//! folders (33b, need 5): the files of the folders below it, so that it
//! needs no description.

use std::collections::BTreeMap;

use ikarita_model::{CONFIG_FOLDER, Fact, FactName, Map, Part, StableName, TEMPLATE_FOLDER};

use super::{NAMES, files_value};

/// True for a part whose stable name is the path of a file of its own.
fn is_file(part: &Part) -> bool {
    let path = part.name.as_str().split_once(':').map(|(_, path)| path);
    part.files.iter().any(|file| Some(file.as_str()) == path)
}

/// Gives each such folder with no files of its own its facts.
pub(crate) fn add_holders(map: &mut Map) {
    let mut children: BTreeMap<&StableName, Vec<usize>> = BTreeMap::new();
    for (at, part) in map.parts.iter().enumerate() {
        if let Some(parent) = &part.parent {
            children.entry(parent).or_default().push(at);
        }
    }
    let of_request = |name: &StableName| {
        [TEMPLATE_FOLDER.value, CONFIG_FOLDER.value]
            .iter()
            .any(|kind| name.as_str().split(':').next() == Some(kind))
    };
    let mut found: Vec<(usize, [Fact; 2])> = Vec::new();
    for (at, part) in map.parts.iter().enumerate() {
        if !of_request(&part.name) || part.is_folder_part() {
            continue;
        }
        let own = children.get(&part.name).map_or(&[][..], Vec::as_slice);
        // A route file such as `config/routes.php` is a part of the folder,
        // but it is no folder.
        let mut labels: Vec<&str> = own
            .iter()
            .map(|&at| &map.parts[at])
            .filter(|part| !is_file(part))
            .map(|part| part.label.as_str())
            .collect();
        labels.sort_unstable();
        let more = labels.len() > NAMES;
        labels.truncate(NAMES);
        labels.extend(more.then_some("…"));
        let mut files = Vec::new();
        let mut open = own.to_vec();
        while let Some(at) = open.pop() {
            let below = &map.parts[at];
            files.extend_from_slice(&below.files);
            open.extend(children.get(&below.name).into_iter().flatten());
        }
        let fact = |name, value| Fact { name, value };
        found.push((
            at,
            [
                fact(FactName::Files, files_value(&files)),
                fact(FactName::Folders, labels.join(", ")),
            ],
        ));
    }
    for (at, facts) in found {
        let has_folders = !facts[1].value.is_empty();
        let own = &mut map.parts[at].facts;
        own.retain(|fact| fact.name != FactName::Folders);
        own.extend(
            facts
                .into_iter()
                .filter(|fact| has_folders || fact.name == FactName::Files),
        );
    }
}
