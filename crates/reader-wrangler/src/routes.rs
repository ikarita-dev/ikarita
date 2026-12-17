//! The hosts of the routes of a Wrangler file (22a, "The hosts of the
//! Wrangler routes"; D307): each pattern of `route` and `routes` of each
//! scope gives the host before its first `/`, with the `main` of the
//! scope. A pattern with `*` in its host gives no host, and keeps the
//! entry of 06a. `workers_dev` names no host.

use ikarita_jsonc::{Node, Value};
use ikarita_model::{NotLookedFor, Place, RouteFact};

/// The entry of a route whose host the map does not know (06a).
pub(crate) const ROUTES: &str = "Worker routes and custom domains";

/// The route facts of a Wrangler file and the entries of the routes with
/// `*` in their host. `mains` are the `main` of each scope, as
/// `served::mains` gives them.
pub(crate) fn routes(
    path: &str,
    top: &Node,
    mains: &[(Option<String>, String)],
) -> (Vec<RouteFact>, Vec<NotLookedFor>) {
    let mut facts = Vec::new();
    let mut entries = Vec::new();
    let environments = top.member("env").and_then(|env| env.node.members());
    let scopes = std::iter::once((None, top)).chain(
        environments
            .into_iter()
            .flatten()
            .map(|member| (Some(member.key.as_str()), &member.node)),
    );
    for (scope, table) in scopes {
        let main = mains
            .iter()
            .find(|(name, _)| name.as_deref() == scope)
            .map(|(_, main)| main);
        for key in ["route", "routes"] {
            let Some(member) = table.member(key) else {
                continue;
            };
            let items: Vec<&Node> = match &member.node.value {
                Value::List(items) => items.iter().collect(),
                _ => vec![&member.node],
            };
            for item in items {
                let line = if item.line == 0 {
                    member.line
                } else {
                    item.line
                };
                let pattern = match &item.value {
                    Value::Text(text) => Some(text.as_str()),
                    Value::Table(_) => item.member("pattern").and_then(|p| match &p.node.value {
                        Value::Text(text) => Some(text.as_str()),
                        _ => None,
                    }),
                    _ => None,
                };
                let host = pattern
                    .map(|p| p.split('/').next().unwrap_or_default().to_ascii_lowercase())
                    .unwrap_or_default();
                // A host with `*`, or a route with no text, keeps the entry;
                // a host with no `main` gives nothing (22a).
                if host.is_empty() || host.contains('*') {
                    entries.push(NotLookedFor {
                        text: ROUTES.to_owned(),
                        place: Some(Place::line(path, line)),
                    });
                } else if let Some(main) = main {
                    facts.push(RouteFact {
                        main_path: main.clone(),
                        host,
                        place: Place::line(path, line),
                    });
                }
            }
        }
    }
    (facts, entries)
}

#[cfg(test)]
mod tests;
