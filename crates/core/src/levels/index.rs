//! The tree of the parts of one map, by number: the parent, the children
//! and the chain of each part. The parts of the map data are sorted by
//! stable name (02c), so the order of the numbers of the parts is the byte
//! order of the stable names. With folders (20a, D252), each folder is one
//! more node after the parts: it is the parent of its items, and its
//! holder is its parent.

use std::collections::HashMap;

use ikarita_model::{Map, Part, Role, StableName};

use super::folders::Folders;

/// The tree of the parts of one map.
pub(crate) struct Index<'a> {
    pub map: &'a Map,
    /// The folders of the map of now, when the levels have folders.
    folders: Option<&'a Folders>,
    by_name: HashMap<&'a StableName, usize>,
    /// The parent of each part, or `None` on level 1.
    pub parent: Vec<Option<usize>>,
    /// The parts whose parent is the part, in order.
    pub children: Vec<Vec<usize>>,
    /// The parts with no parent, in order.
    pub roots: Vec<usize>,
    /// The chain of each part from level 1: its top part first, the part
    /// itself last.
    pub chains: Vec<Vec<usize>>,
}

impl<'a> Index<'a> {
    pub(crate) fn new(map: &'a Map) -> Self {
        Index::with_folders(map, None)
    }

    /// The tree of a map with the folders of the map of now: a part of
    /// level 1 is inside its holder folder (20a). The map can be the
    /// compared map: its parts go into the folders of now.
    pub(crate) fn with_folders(map: &'a Map, folders: Option<&'a Folders>) -> Self {
        let list = folders.map_or(&[][..], |folders| &folders.list[..]);
        let count = map.parts.len();
        let mut by_name: HashMap<&StableName, usize> = map
            .parts
            .iter()
            .enumerate()
            .map(|(at, part)| (&part.name, at))
            .collect();
        for (at, folder) in list.iter().enumerate() {
            by_name.insert(&folder.name, count + at);
        }
        let mut parent: Vec<Option<usize>> = map
            .parts
            .iter()
            .map(|part| match &part.parent {
                Some(name) => by_name.get(name).copied(),
                None => folders
                    .and_then(|folders| folders.holder_of(part))
                    .and_then(|folder| by_name.get(&folder.name).copied()),
            })
            .collect();
        parent.extend(list.iter().map(|folder| {
            folder
                .holder
                .as_ref()
                .and_then(|name| by_name.get(name).copied())
        }));
        let mut children = vec![Vec::new(); parent.len()];
        let mut roots = Vec::new();
        for (at, up) in parent.iter().enumerate() {
            match up {
                Some(up) => children[*up].push(at),
                None => roots.push(at),
            }
        }
        let chains = chains(&parent);
        Index {
            map,
            folders,
            by_name,
            parent,
            children,
            roots,
            chains,
        }
    }

    /// The number of nodes: the parts, then the folders.
    pub(crate) fn len(&self) -> usize {
        self.parent.len()
    }

    /// True for the node of a folder.
    pub(crate) fn is_folder(&self, at: usize) -> bool {
        at >= self.map.parts.len()
    }

    /// True for a box of the band `code`: a code part or a folder.
    pub(crate) fn is_code(&self, at: usize) -> bool {
        self.is_folder(at) || self.part(at).role.is_code()
    }

    /// True for a part with the role `outside` (21d).
    pub(crate) fn is_outside_role(&self, at: usize) -> bool {
        !self.is_folder(at) && self.part(at).role == Role::Outside
    }

    /// The number of the part with this stable name.
    pub(crate) fn find(&self, name: &StableName) -> Option<usize> {
        self.by_name.get(name).copied()
    }

    pub(crate) fn part(&self, at: usize) -> &'a Part {
        &self.map.parts[at]
    }

    pub(crate) fn name(&self, at: usize) -> &'a StableName {
        match at.checked_sub(self.map.parts.len()) {
            Some(folder) => {
                let folders = self.folders.expect("a folder node has folders");
                &folders.list[folder].name
            }
            None => &self.map.parts[at].name,
        }
    }

    /// True when the part has parts inside, so it has a level (07b).
    pub(crate) fn has_level(&self, at: usize) -> bool {
        !self.children[at].is_empty()
    }

    /// The parts of the level of `open` (level 1 for `None`).
    pub(crate) fn inside(&self, open: Option<usize>) -> &[usize] {
        match open {
            Some(at) => &self.children[at],
            None => &self.roots,
        }
    }
}

/// The chain of each part, from the top part down to the part. A parent
/// chain that loops (a defect of the map data) stops where it repeats, so
/// that the work stays bounded. The chain of a part reuses the chain of
/// its parent when that is already made: the work grows with the parts
/// times the depth of the tree.
fn chains(parent: &[Option<usize>]) -> Vec<Vec<usize>> {
    let mut chains: Vec<Option<Vec<usize>>> = vec![None; parent.len()];
    for start in 0..parent.len() {
        if chains[start].is_some() {
            continue;
        }
        // Walk up to a part whose chain is known, or to level 1.
        let mut path = vec![start];
        let mut next = parent[start];
        let mut base: Vec<usize> = Vec::new();
        while let Some(up) = next {
            if let Some(known) = &chains[up] {
                base.clone_from(known);
                break;
            }
            if path.contains(&up) || path.len() > parent.len() {
                break;
            }
            path.push(up);
            next = parent[up];
        }
        for &at in path.iter().rev() {
            base.push(at);
            chains[at] = Some(base.clone());
        }
    }
    chains.into_iter().map(Option::unwrap_or_default).collect()
}
