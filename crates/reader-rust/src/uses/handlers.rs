//! The owner of a route by its handler (04d, D365): the handler path
//! resolves by the rules of 04c in the module of the call. When it gives a
//! module part of the same crate, that module owns the route. Else the
//! owner by place stays: a closure, a function of the same module, a
//! function in another crate, a re-export.

use ikarita_model::StableName;

use super::{aliases, crate_names};
use crate::crates::Crate;
use crate::lookup::{At, Lookup};
use crate::module_ids::ROOT;
use crate::parts::CrateCode;
use crate::patterns::RouteHandler;

/// The new owner of each route, in the order of `routes`; `None` when the
/// owner by place stays. Each route comes with the index of its crate.
pub(crate) fn handler_owners(
    crates: &[Crate],
    codes: &[CrateCode],
    routes: &[(usize, RouteHandler)],
) -> Vec<Option<StableName>> {
    if routes.is_empty() {
        return Vec::new();
    }
    let lookup = crate_names::lookup(crates, codes);
    routes
        .iter()
        .map(|(krate, route)| owner(&lookup, codes, *krate, route))
        .collect()
}

fn owner(
    lookup: &Lookup,
    codes: &[CrateCode],
    krate: usize,
    route: &RouteHandler,
) -> Option<StableName> {
    let code = codes.get(krate)?;
    let file = route.entry.place.path.as_str();
    // The module of the call: a scope of the file whose part is the owner
    // by place.
    let at = code
        .targets
        .iter()
        .enumerate()
        .find_map(|(target, target_code)| {
            target_code.scopes.iter().find_map(|scope| {
                let name = if scope.module == ROOT {
                    Some(target_code.root.as_ref().unwrap_or(&code.name))
                } else {
                    target_code.modules.get(&scope.module)
                };
                (scope.file == file && name == Some(&route.owner)).then_some(At {
                    krate,
                    target,
                    node: scope.module,
                })
            })
        })?;
    let target_code = code.targets.get(at.target)?;
    let codes_of_module = target_code
        .scopes
        .iter()
        .filter(|scope| scope.module == at.node)
        .map(|scope| scope.code());
    let table = lookup.alias_table(at, aliases(codes_of_module));
    let to = lookup.resolve(at, &route.path, false, &table)?;
    let is_module = code
        .targets
        .iter()
        .any(|target| target.modules.values().any(|module| module == to));
    (is_module && *to != route.owner).then(|| to.clone())
}

#[cfg(test)]
mod tests;
