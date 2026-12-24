use std::collections::BTreeSet;

use ikarita_model::{Budget, Place};

use super::controllers::Controller;
use super::template::Order;
use super::{Cake, Connected};
use crate::cake::delimited;
use crate::entries::{NO_ROUTE, entry};
use crate::routes::{Drawn, Target};

/// One route with a value for each of its keys that names code.
struct Found {
    at: usize,
    path: String,
    target: Target,
    /// `/orders/index/*`: `/orders` says it better, when a route gives it.
    index: bool,
}

/// The parts of the full name of a controller: its plugin or app, its
/// prefix with a `\` at its end, and its name.
fn parts(known: &Controller) -> Option<(&str, &str, &str)> {
    let (space, rest) = known.folder.split_once("\\Controller\\")?;
    Some((space, rest, &known.name))
}

impl Cake<'_> {
    /// The routes of the map, from the calls in their order.
    pub(super) fn finish(mut self) -> Drawn {
        let list = std::mem::take(&mut self.list);
        let order = Order::new(&list);
        // The routes that another one hides cost too, but take no place of
        // the routes of the map.
        let mut walk = Budget::default();
        let mut found = Vec::new();
        for (at, route) in list.iter().enumerate() {
            let keys = ["plugin", "prefix", "controller", "action"];
            if !keys.iter().any(|key| route.template.has(key)) {
                found.push(self.fixed(at, route));
                continue;
            }
            for one in self.expand(at, route, &mut walk) {
                if !order.hides(&list, at, &one.path, &mut walk) {
                    found.push(one);
                }
            }
        }
        let short: BTreeSet<String> = found
            .iter()
            .filter(|one| !one.index)
            .filter_map(|one| match &one.target {
                Target::Class(class, Some(action)) if action == "index" => Some(class.clone()),
                _ => None,
            })
            .collect();
        let mut reached = BTreeSet::new();
        for one in found {
            if let Target::Class(class, _) = &one.target {
                if one.index && short.contains(class) {
                    continue;
                }
                reached.insert(class.to_ascii_lowercase());
            }
            let route = &list[one.at];
            self.out
                .route(&route.methods, &one.path, &one.target, &route.spot.place);
        }
        // Without this, a person takes the controller for dead code.
        if !list.is_empty() && !self.out.budget.is_spent() && !walk.is_spent() {
            let lost = self.controllers.iter().filter(|known| {
                !known.needs_none && !reached.contains(&known.class().to_ascii_lowercase())
            });
            self.out.entries.extend(
                lost.map(|known| entry(NO_ROUTE, Some(Place::line(&known.path, known.line)))),
            );
        }
        if walk.is_spent() {
            self.out.budget.stop();
        }
        self.out
    }

    /// The namespace of the controllers of a route.
    fn folder(&self, route: &Connected) -> String {
        let space = match &route.goal.plugin {
            Some(plugin) => plugin.replace('/', "\\"),
            None => self.space.clone(),
        };
        let prefix = route.goal.prefix.as_ref();
        let prefix = prefix.map_or(String::new(), |prefix| {
            format!("{}\\", prefix.replace('/', "\\"))
        });
        format!("{space}\\Controller\\{prefix}")
    }

    fn fixed(&self, at: usize, route: &Connected) -> Found {
        let target = match &route.goal.controller {
            Some(name) => {
                let class = route.class.class_name(name);
                let class = format!("{}{class}Controller", self.folder(route));
                Target::Class(class, Some(route.action()))
            }
            None => Target::Unknown,
        };
        Found {
            at,
            path: route.template.path(|_| None),
            target,
            index: false,
        }
    }

    /// One route for each controller and each action that the keys of the
    /// path can name. A key of the path wins over an option with its name.
    fn expand(&self, at: usize, route: &Connected, walk: &mut Budget) -> Vec<Found> {
        let (template, class) = (&route.template, route.class);
        let has = |key: &str| template.has(key);
        let unknown = || {
            vec![Found {
                at,
                path: template.path(|_| None),
                target: Target::Unknown,
                index: false,
            }]
        };
        let name = match &route.goal.controller {
            _ if has("controller") => None,
            Some(name) => Some(class.class_name(name)),
            None => return unknown(),
        };
        if route.goal.open && !has("action") {
            return unknown();
        }
        let folder = self.folder(route);
        let (space, prefix) = folder
            .split_once("\\Controller\\")
            .unwrap_or((&self.space, ""));
        let mut found = Vec::new();
        let mut named = false;
        for known in &self.controllers {
            if !walk.steps(1 + known.actions.len()) {
                break;
            }
            let Some((of, under, short)) = parts(known) else {
                continue;
            };
            let under_short = under.trim_end_matches('\\');
            // One key is one word of the path.
            let fits = if has("plugin") {
                of != self.space && !of.contains('\\')
            } else {
                of == space
            } && if has("prefix") {
                !under.is_empty() && !under_short.contains('\\')
            } else {
                under == prefix
            };
            let word = class.controller(short);
            if !fits || name.as_ref().is_some_and(|name| name != short) {
                continue;
            }
            named = true;
            if has("controller") && !route.limits.controller(&word) {
                continue;
            }
            for action in &known.actions {
                let end = class.action(action);
                let is_one = if has("action") {
                    route.limits.action(&end)
                } else {
                    *action == route.action()
                };
                if !is_one {
                    continue;
                }
                let path = template.path(|key| match key {
                    "controller" => Some(word.clone()),
                    "action" => Some(end.clone()),
                    "plugin" => Some(class.controller(of)),
                    "prefix" if self.colons => Some(delimited(under_short, '_')),
                    "prefix" => Some(under_short.to_owned()),
                    _ => None,
                });
                if !walk.item(path.len()) {
                    return found;
                }
                found.push(Found {
                    at,
                    path,
                    target: Target::Class(known.class(), Some(action.clone())),
                    index: has("action") && has("controller") && action == "index",
                });
            }
        }
        if !named && name.is_some() {
            return unknown();
        }
        found
    }
}
