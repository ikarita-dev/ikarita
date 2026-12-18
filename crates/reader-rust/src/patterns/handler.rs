//! The routes whose handler is a path (04d, D365): the relations step
//! resolves the path, and the route moves from its owner by place to the
//! module of the handler.

use std::collections::HashMap;

use ikarita_model::{EntryPoint, PartFact, StableName};

use crate::code::CodePath;

/// An entry point whose handler is a path (D365): the relations step
/// resolves the path, and moves the entry point from its owner by place
/// to the module of the handler.
#[derive(Clone, Debug)]
pub(crate) struct RouteHandler {
    /// The owner by place.
    pub owner: StableName,
    pub entry: EntryPoint,
    pub path: CodePath,
}

/// Moves each route whose handler resolved to a module of its crate from
/// its owner by place to that module (D365). `owners` is in the order of
/// `routes`.
pub(crate) fn move_routes(
    parts: &mut [PartFact],
    routes: Vec<(usize, RouteHandler)>,
    owners: Vec<Option<StableName>>,
) {
    let index: HashMap<StableName, usize> = parts
        .iter()
        .enumerate()
        .map(|(at, part)| (part.name.clone(), at))
        .collect();
    for ((_, route), owner) in routes.into_iter().zip(owners) {
        let (Some(owner), Some(&from)) = (owner, index.get(&route.owner)) else {
            continue;
        };
        let Some(&to) = index.get(&owner) else {
            continue;
        };
        let entries = &mut parts[from].entry_points;
        if let Some(at) = entries.iter().position(|entry| *entry == route.entry) {
            let entry = entries.remove(at);
            parts[to].entry_points.push(entry);
        }
    }
}
