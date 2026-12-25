//! The routes of a router with their complete paths: each route passes the
//! prefixes of the routers around it.

use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

use ikarita_model::{Budget, HOLE, Place};

use super::{AxumRoute, NOT_LITERAL, Router, Routers, UNREADABLE};
use crate::request::outline::{At, MethodCall, Step};

/// The routers around a route as the routes are listed.
pub(super) struct Around<'r> {
    pub given: &'r [Option<Rc<Router>>],
    pub up: Option<&'r Around<'r>>,
}

/// The routes of one root as they are listed.
pub(super) struct Listed {
    /// Each router with its call and its prefix, one time.
    seen: HashSet<(*const Router, *const Around<'static>, String)>,
    /// The functions of the routers around the place, from the root.
    through: Vec<usize>,
    /// Each route with the functions that it passes.
    pub found: BTreeMap<AxumRoute, Vec<usize>>,
}

impl Listed {
    pub(super) fn from(function: usize) -> Self {
        Listed {
            seen: HashSet::new(),
            through: vec![function],
            found: BTreeMap::new(),
        }
    }

    fn add(&mut self, route: AxumRoute) {
        let own = self.found.entry(route).or_default();
        for function in &self.through {
            if !own.contains(function) {
                own.push(*function);
            }
        }
    }
}

impl Routers<'_, '_> {
    /// Adds the routes of a router with this prefix. False at the end of
    /// the budget.
    pub(super) fn list(
        &mut self,
        router: &Rc<Router>,
        prefix: &str,
        around: &Around<'_>,
        budget: &mut Budget,
        listed: &mut Listed,
    ) -> bool {
        // The same router with the same prefix in the same call.
        let place = std::ptr::from_ref(around).cast();
        if !budget.steps(1) || !budget.bytes(prefix.len()) {
            return false;
        }
        if !listed
            .seen
            .insert((Rc::as_ptr(router), place, prefix.to_owned()))
        {
            return true;
        }
        match router.as_ref() {
            Router::Route(function, at) => self.route(*function, *at, prefix, budget, listed),
            Router::Given(place) => {
                let given = around.given.get(*place).cloned().flatten();
                match (given, around.up) {
                    (Some(given), Some(up)) => self.list(&given, prefix, up, budget, listed),
                    _ => true,
                }
            }
            Router::Join(all) => {
                let mut all = all.iter();
                all.all(|own| self.list(own, prefix, around, budget, listed))
            }
            Router::Nest(own, inner) => {
                let own = own.strip_suffix('/').unwrap_or(own);
                let prefix = format!("{prefix}{own}");
                self.list(inner, &prefix, around, budget, listed)
            }
            Router::Of(function, own, given) => {
                let inside = Around {
                    given,
                    up: Some(around),
                };
                listed.through.push(*function);
                let complete = self.list(own, prefix, &inside, budget, listed);
                listed.through.pop();
                complete
            }
        }
    }

    /// Adds the entry points of one call of `.route` or `.fallback`.
    pub(super) fn route(
        &mut self,
        function: usize,
        at: At,
        prefix: &str,
        budget: &mut Budget,
        listed: &mut Listed,
    ) -> bool {
        self.listed.insert((function, at));
        let source = &self.follower.index.functions[function];
        let steps = &source.item.steps;
        let Some(Step::Method(call)) = steps.get(at as usize) else {
            return true;
        };
        let line = Place::line(source.file, call.line);
        let (path, place, answers) = if call.name == "fallback" {
            let answer = self.answer(function, call.args.first().copied().flatten());
            ("/*".to_owned(), line, vec![("ANY", answer)])
        } else {
            let Some((path, place)) = self.path(function, call) else {
                self.entries.insert((NOT_LITERAL, line));
                return true;
            };
            if path.contains(HOLE) {
                self.entries.insert((NOT_LITERAL, line.clone()));
            }
            let methods = call.args.get(1).copied().flatten();
            let methods = methods.and_then(|at| self.methods(function, at));
            let Some(answers) = methods else {
                self.entries.insert((UNREADABLE, line));
                return true;
            };
            (path, place, answers)
        };
        let full = if path == "/" && !prefix.is_empty() {
            prefix.to_owned()
        } else {
            format!("{prefix}{path}")
        };
        for (word, answer) in answers {
            if !budget.item(word.len() + 1 + full.len()) {
                return false;
            }
            listed.add(AxumRoute {
                label: format!("{word} {full}"),
                place: place.clone(),
                inside: function,
                answer,
            });
        }
        true
    }

    /// The path of a route and its place; `None` when nothing of it is
    /// fixed.
    fn path(&self, function: usize, call: &MethodCall) -> Option<(String, Place)> {
        let source = &self.follower.index.functions[function];
        let at = call.args.first().copied().flatten()?;
        let Some(Step::Text(text, line)) = source.item.steps.get(at as usize) else {
            return None;
        };
        let path = self.follower.fixed(text, source.module);
        let fixed = path.chars().any(|c| c != HOLE);
        fixed.then(|| (path, Place::line(source.file, *line)))
    }
}
