//! The tree of the parts of one map, by number: the parent, the children
//! and the chain of each part. The parts of the map data are sorted by
//! stable name (02c), so the order of the numbers is the byte order of the
//! stable names.

use std::collections::HashMap;

use ikarita_model::{Map, Part, StableName};

/// The tree of the parts of one map.
pub(crate) struct Index<'a> {
    pub map: &'a Map,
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
        let by_name: HashMap<&StableName, usize> = map
            .parts
            .iter()
            .enumerate()
            .map(|(at, part)| (&part.name, at))
            .collect();
        let parent: Vec<Option<usize>> = map
            .parts
            .iter()
            .map(|part| {
                part.parent
                    .as_ref()
                    .and_then(|name| by_name.get(name).copied())
            })
            .collect();
        let mut children = vec![Vec::new(); map.parts.len()];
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
            by_name,
            parent,
            children,
            roots,
            chains,
        }
    }

    /// The number of the part with this stable name.
    pub(crate) fn find(&self, name: &StableName) -> Option<usize> {
        self.by_name.get(name).copied()
    }

    pub(crate) fn part(&self, at: usize) -> &'a Part {
        &self.map.parts[at]
    }

    pub(crate) fn name(&self, at: usize) -> &'a StableName {
        &self.map.parts[at].name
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
