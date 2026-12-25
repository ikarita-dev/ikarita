//! `resources :x` and `resource :x` (27e, "The routes"): the seven
//! actions of Rails with `only:` and `except:`, the options `controller:`,
//! `path:`, `param:`, `module:`, `shallow:` and `concerns:`, and the
//! block of nested routes.

use super::scope::{Resource, Scope, join};
use super::{Draw, Route, option, path_text, word, words};
use crate::parse::Arg;

/// The actions of `resources`: the action, the method, true for an
/// action on one member, and the segment after the path.
const PLURAL: [(&str, &str, bool, &str); 8] = [
    ("index", "GET", false, ""),
    ("create", "POST", false, ""),
    ("new", "GET", false, "new"),
    ("edit", "GET", true, "edit"),
    ("show", "GET", true, ""),
    ("update", "PATCH", true, ""),
    ("update", "PUT", true, ""),
    ("destroy", "DELETE", true, ""),
];

impl Draw<'_> {
    /// The routes of `resources` (`plural`) or `resource`, and of its
    /// block.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn resources(
        &mut self,
        source: usize,
        index: usize,
        plural: bool,
        args: &[Arg],
        inner: &[usize],
        scope: &Scope,
        depth: usize,
    ) {
        let names: Vec<String> = args
            .iter()
            .take_while(|arg| !matches!(arg, Arg::Pair(..)))
            .filter_map(word)
            .collect();
        // `scope only: :index` counts for a resource with none of the two.
        let has_own = option(args, "only").or(option(args, "except")).is_some();
        let actions = if has_own { args } else { &scope.actions };
        let only = option(actions, "only").map(words);
        let except = option(actions, "except").map(words).unwrap_or_default();
        let param = option(args, "param")
            .and_then(word)
            .unwrap_or_else(|| "id".to_owned());
        let shallow = matches!(option(args, "shallow"), Some(Arg::Bool(true)));
        let place = self.place(source, index);
        for name in names {
            let mut module_scope = scope.clone();
            if let Some(module) = option(args, "module").and_then(word) {
                module_scope.module = Some(scope.full(&module));
            }
            let controller =
                module_scope.full(&option(args, "controller").and_then(word).unwrap_or_else(
                    || {
                        if plural {
                            name.clone()
                        } else {
                            self.rules.plural(&name)
                        }
                    },
                ));
            let segment = option(args, "path").map_or_else(|| name.clone(), path_text);
            let nested_param = format!("{}_{param}", self.rules.singular(&name));
            let own_nested = if plural {
                format!("{}/:{nested_param}", join("", &segment))
            } else {
                join("", &segment)
            };
            // As Rails: `shallow` holds for a resource inside a plural
            // resource, also when the option is on the resource itself.
            let shallow_here = (scope.shallow || shallow)
                && scope.resource.as_ref().is_some_and(|parent| parent.plural);
            let collection = match (&scope.resource, shallow_here) {
                (Some(parent), true) => join(
                    &format!("{}{}", scope.shallow_path, parent.own_nested),
                    &segment,
                ),
                _ => join(&scope.path, &segment),
            };
            let member = match (plural, shallow_here) {
                (false, _) => collection.clone(),
                (true, true) => format!("{}/:{param}", join(&scope.shallow_path, &segment)),
                (true, false) => format!("{collection}/:{param}"),
            };
            let nested = if plural {
                format!("{collection}/:{nested_param}")
            } else {
                collection.clone()
            };
            for (action, method, on_member, end) in PLURAL {
                let listed = only
                    .as_ref()
                    .is_none_or(|only| only.iter().any(|a| a == action))
                    && !except.iter().any(|a| a == action);
                if !listed || (!plural && action == "index") {
                    continue;
                }
                let base = if on_member { &member } else { &collection };
                // `resource :x` has `new` beside its member path.
                self.push(Route {
                    method,
                    path: join(base, end),
                    controller: Some(controller.clone()),
                    action: Some(action.to_owned()),
                    place: place.clone(),
                });
            }
            let next = Scope {
                path: nested.clone(),
                module: module_scope.module.clone(),
                controller: Some(controller.clone()),
                resource: Some(Resource {
                    plural,
                    controller,
                    collection,
                    member,
                    nested,
                    own_nested,
                }),
                shallow: scope.shallow || shallow,
                shallow_path: scope.shallow_path.clone(),
                actions: scope.actions.clone(),
                options: scope.options.clone(),
            };
            for concern in option(args, "concerns").map(words).unwrap_or_default() {
                self.concern(&concern, &next, depth);
            }
            self.block(source, inner, &next, depth + 1);
        }
    }
}
