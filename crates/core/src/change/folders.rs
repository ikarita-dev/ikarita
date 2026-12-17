//! The marks of the folders (20a, "The change view", D254): a folder is
//! `new` when each part of level 1 that it holds is new, else `changed`
//! when one part that it holds has a mark; never removed. The inside
//! counts give the number of the parts of level 1 that it holds, by mark.

use std::collections::{BTreeMap, HashMap};

use ikarita_model::{Map, StableName};

use super::Mark;
use crate::levels::Folders;

/// The inside counts of one folder with a mark.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderChange {
    pub folder: StableName,
    pub new: usize,
    /// Changed or changed inside.
    pub changed: usize,
    pub removed: usize,
}

/// The mark and the inside counts of each folder with a mark, by folder.
pub(crate) fn folder_marks(
    folders: &Folders,
    now: &Map,
    before: &Map,
    marks: &HashMap<&StableName, Mark>,
) -> Vec<(Mark, FolderChange)> {
    // The marks of the parts of level 1 that each folder holds, at each
    // depth, in now or in the compared map. A part in both maps counts one
    // time.
    let mut held: BTreeMap<&StableName, BTreeMap<&StableName, Option<Mark>>> = BTreeMap::new();
    for part in now.parts.iter().chain(&before.parts) {
        for folder in folders.chain_of(part) {
            held.entry(&folder.name)
                .or_default()
                .insert(&part.name, marks.get(&part.name).copied());
        }
    }
    held.into_iter()
        .filter_map(|(folder, parts)| {
            let mut counts = FolderChange {
                folder: folder.clone(),
                new: 0,
                changed: 0,
                removed: 0,
            };
            for mark in parts.values().flatten() {
                match mark {
                    Mark::New => counts.new += 1,
                    Mark::Changed => counts.changed += 1,
                    Mark::Removed => counts.removed += 1,
                    Mark::MayBeAffected => {}
                }
            }
            let mark = if counts.new == parts.len() {
                Mark::New
            } else if counts.new + counts.changed + counts.removed > 0 {
                Mark::Changed
            } else {
                return None;
            };
            Some((mark, counts))
        })
        .collect()
}
