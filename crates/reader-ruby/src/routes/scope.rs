//! The scope of a block of routes (27e, "The routes"): the path before
//! each route, the folder of the controllers (`module`), the controller
//! of a `controller :x do` or of a resource, the resource around, and
//! the rule of `shallow`.

use super::{option, path_text, word};
use crate::parse::Arg;
use ikarita_model::HOLE;

/// The resource around a block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Resource {
    /// True for `resources`, false for `resource`.
    pub plural: bool,
    /// The controller as a path (`admin/orders`).
    pub controller: String,
    /// `/orders`.
    pub collection: String,
    /// `/orders/:id`; for `resource`, the same as `collection`.
    pub member: String,
    /// `/orders/:order_id`: the path of the resources inside it.
    pub nested: String,
    /// `/orders/:order_id` from the resource alone, for `shallow`.
    pub own_nested: String,
}

/// The options that `with_options` gives to each call of its block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Options {
    /// For the calls with no receiver.
    plain: Vec<Arg>,
    /// For the calls of `|options|`, by this name; the nearest is last.
    named: Vec<(String, Vec<Arg>)>,
}

impl Options {
    /// The arguments of a call with the options around it; `None` for a
    /// receiver that is no name of a `with_options`. The option of the call
    /// itself wins, because the first one with a name counts.
    pub(crate) fn of(&self, receiver: Option<&str>, args: &[Arg]) -> Option<Vec<Arg>> {
        let more = match receiver {
            None => &self.plain,
            Some(name) => {
                let mut named = self.named.iter().rev();
                &named.find(|(own, _)| own == name)?.1
            }
        };
        Some(args.iter().chain(more).cloned().collect())
    }

    /// The options in the block of `with_options` with these arguments.
    pub(crate) fn enter(&self, param: Option<&str>, args: Vec<Arg>) -> Self {
        let mut next = self.clone();
        match param {
            Some(name) => next.named.push((name.to_owned(), args)),
            None => next.plain = args,
        }
        next
    }
}

/// The scope of a block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Scope {
    /// The path before each route: `""` or `/admin`.
    pub path: String,
    /// The folder of the controllers: `admin`.
    pub module: Option<String>,
    /// The controller of the routes with no controller of their own.
    pub controller: Option<String>,
    pub resource: Option<Resource>,
    /// True inside `shallow` or a resource with `shallow: true`.
    pub shallow: bool,
    /// The path of the shallow routes: the paths of the namespaces.
    pub shallow_path: String,
    /// `only:` and `except:` of the `scope` or `namespace` around.
    pub actions: Vec<Arg>,
    pub options: Options,
}

/// A path with its segment: `""` and `orders` give `/orders`. A segment
/// loses each `/` at its start and `(.:format)` at its end.
pub(crate) fn join(base: &str, segment: &str) -> String {
    let segment = segment.trim_start_matches('/');
    let segment = segment.strip_suffix("(.:format)").unwrap_or(segment);
    let segment = segment.trim_end_matches('/');
    if segment.is_empty() {
        base.to_owned()
    } else {
        format!("{base}/{segment}")
    }
}

/// The action of a path: its text when it is one plain word.
fn action_of(path: &str) -> Option<String> {
    let word = path.trim_matches('/');
    let plain = !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    plain.then(|| word.replace('-', "_"))
}

impl Scope {
    /// The controller path of a name in this scope: `orders` in
    /// `namespace :admin` is `admin/orders`; `/orders` stays `orders`.
    pub(crate) fn full(&self, name: &str) -> String {
        if let Some(top) = name.strip_prefix('/') {
            return top.to_owned();
        }
        match &self.module {
            Some(module) => format!("{module}/{name}"),
            None => name.to_owned(),
        }
    }

    /// The path of a route of this scope; `on` is `member` or
    /// `collection` for the option `on:` in a resource.
    pub(crate) fn route_path(&self, path: &str, on: Option<&str>) -> String {
        let base = match (on, &self.resource) {
            (Some("member"), Some(resource)) => &resource.member,
            (Some("collection"), Some(resource)) => &resource.collection,
            _ => &self.path,
        };
        let full = join(base, path);
        if full.is_empty() {
            "/".to_owned()
        } else {
            full
        }
    }

    /// The scope of the block of `namespace`, `scope`, `controller`,
    /// `constraints`, `defaults`, `nested`, `shallow`, `member` and
    /// `collection`.
    pub(crate) fn enter(&self, method: &str, args: &[Arg]) -> Scope {
        let mut next = self.clone();
        let first = args.first().and_then(word);
        if matches!(method, "namespace" | "scope") {
            let own = ["only", "except"].iter().filter_map(|key| {
                let value = option(args, key)?.clone();
                let key = Box::new(Arg::Sym((*key).to_owned()));
                Some(Arg::Pair(key, Box::new(value)))
            });
            let own: Vec<Arg> = own.collect();
            if !own.is_empty() {
                next.actions = own;
            }
        }
        match method {
            "namespace" => {
                let Some(name) = first else {
                    return next;
                };
                let path = option(args, "path").map_or_else(|| name.clone(), path_text);
                let module = option(args, "module").and_then(word).unwrap_or(name);
                next.path = join(&self.path, &path);
                next.shallow_path = join(&self.shallow_path, &path);
                next.module = Some(self.full(&module));
                next.controller = None;
                next.resource = None;
            }
            "scope" => {
                let first = args.first().filter(|arg| !matches!(arg, Arg::Pair(..)));
                if let Some(path) = first.or_else(|| option(args, "path")).map(path_text) {
                    next.path = join(&self.path, &path);
                }
                if let Some(module) = option(args, "module").and_then(word) {
                    next.module = Some(self.full(&module));
                }
                if let Some(controller) = option(args, "controller").and_then(word) {
                    next.controller = Some(next.full(&controller));
                }
                if let Some(path) = option(args, "shallow_path").map(path_text) {
                    next.shallow_path = join(&self.shallow_path, &path);
                }
            }
            "controller" => {
                if let Some(name) = first {
                    next.controller = Some(self.full(&name));
                }
            }
            "nested" | "member" | "collection" => {
                if let Some(resource) = &self.resource {
                    next.path = match method {
                        "nested" => resource.nested.clone(),
                        "member" => resource.member.clone(),
                        _ => resource.collection.clone(),
                    };
                }
            }
            "shallow" => next.shallow = true,
            _ => {}
        }
        next
    }

    /// The controller and the action of a route: by `to:` (`"c#a"`, or
    /// an action), by `controller:` and `action:`, by the scope, or by a
    /// path `c/a`. `None` for a `to:` that is no text (a redirect, a
    /// lambda, a Rack app): no route.
    pub(crate) fn target(
        &self,
        path: &str,
        to: Option<&Arg>,
        args: &[Arg],
    ) -> Option<(Option<String>, Option<String>)> {
        let action_option = option(args, "action").and_then(word);
        let controller_option = option(args, "controller").and_then(word);
        if let Some(to) = to {
            let text = match to {
                Arg::Str(text) | Arg::Sym(text) => text,
                // `to: "pages##{page}"`: the controller with no action.
                Arg::Open(text) => {
                    let controller = text.split_once('#').map(|(controller, _)| controller);
                    let fixed = controller.filter(|name| !name.contains(HOLE) && !name.is_empty());
                    return Some((fixed.map(|name| self.full(name)), None));
                }
                _ => return None,
            };
            return Some(match text.split_once('#') {
                Some((controller, action)) => {
                    let controller = if controller.is_empty() {
                        self.controller.clone()
                    } else {
                        Some(self.full(controller))
                    };
                    (controller, Some(action.to_owned()))
                }
                None => (
                    controller_option
                        .map(|c| self.full(&c))
                        .or_else(|| self.controller.clone()),
                    Some(text.clone()),
                ),
            });
        }
        let action = action_option.or_else(|| action_of(path));
        if let Some(controller) = controller_option {
            return Some((Some(self.full(&controller)), action));
        }
        if self.controller.is_some() {
            return Some((self.controller.clone(), action));
        }
        // `get "photos/search"`: the controller `photos`, the action
        // `search`.
        let trimmed = path.trim_matches('/');
        if let Some((controller, action)) = trimmed.rsplit_once('/')
            && let (Some(_), Some(action)) = (
                action_of(controller.replace('/', "_").as_str()),
                action_of(action),
            )
        {
            return Some((Some(self.full(controller)), Some(action)));
        }
        Some((None, action))
    }
}
