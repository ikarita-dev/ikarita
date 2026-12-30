//! The code that answers each address: a function, or a class with a method or
//! an action.

use std::collections::{BTreeSet, HashMap};

use super::code::{Code, Id, Value};
use super::django::has_verbs;
use super::outline::{Ex, Guard};
use super::reach::{Reach, View};
use super::ways::Calls;
use crate::routes::{Included, Route, django::DJANGO};

/// The functions that answer the routes.
pub(super) struct Answers<'c, 'r> {
    code: &'c Code<'r>,
    calls: &'c Calls<'r>,
    reach: &'c Reach<'c, 'r>,
    included: &'c [Included],
    /// Each function by the line of its name.
    by_line: HashMap<(usize, u32), Id>,
}

impl<'c, 'r> Answers<'c, 'r> {
    pub(super) fn new(
        code: &'c Code<'r>,
        calls: &'c Calls<'r>,
        reach: &'c Reach<'c, 'r>,
        included: &'c [Included],
    ) -> Self {
        let all = code.functions().filter(|id| id.at > 0);
        Answers {
            code,
            calls,
            reach,
            included,
            by_line: all
                .map(|id| ((id.file, code.function(id).line), id))
                .collect(),
        }
    }

    /// The class that answers, with the method or the action of the address; or
    /// the function that asks for the method.
    pub(super) fn view(&self, route: &Route) -> Option<View> {
        let verb = route.method.clone();
        let Some(view) = &route.view else {
            let to = self.of(route).filter(|_| route.pattern == DJANGO)?;
            let own = self.code.function(to);
            let asks = own.guards.iter().any(Guard::is_method);
            return (asks && has_verbs(own)).then(|| View {
                class: to,
                is_function: true,
                does: String::new(),
                label: verb.clone(),
                verb,
            });
        };
        let file = self.code.file(&view.class.path)?;
        let mut all = self.code.outlines[file].classes.iter();
        let at = all.position(|own| Some(own.line) == view.class.line)?;
        let of_action = |action: &String| {
            let to = self.of(route).map(|to| self.code.function(to));
            let asks =
                to.is_some_and(|own| has_verbs(own) && own.guards.iter().any(Guard::is_method));
            if asks {
                format!("{verb} {action}")
            } else {
                action.clone()
            }
        };
        Some(View {
            class: Id { file, at },
            is_function: false,
            does: view.action.clone().unwrap_or_else(|| verb.to_lowercase()),
            label: view.action.as_ref().map_or_else(|| verb.clone(), of_action),
            verb,
        })
    }

    pub(super) fn of(&self, route: &Route) -> Option<Id> {
        let file = self.code.file(&route.place.path)?;
        let line = route.place.line?;
        if let Some(id) = self.by_line.get(&(file, line)) {
            return Some(*id);
        }
        // `app.add_api_route("/a", show)` with a function that is near.
        self.calls.at(file, line).iter().find_map(|(scope, call)| {
            let answer = call.at(1, "endpoint")?;
            match self.code.value(answer, *scope, 0)? {
                Value::Function(id) => Some(id),
                _ => None,
            }
        })
    }

    /// The functions of the `dependencies` of the route, of its router and of
    /// each router around it.
    pub(super) fn around(&self, route: &Route) -> BTreeSet<Id> {
        let mut found = BTreeSet::new();
        let mut front: Vec<_> = route.added.iter().collect();
        let mut seen = Vec::new();
        while let Some(added) = front.pop() {
            if seen.contains(&added) {
                continue;
            }
            seen.push(added);
            self.dependencies(&added.path, added.line, &mut found);
            self.dependencies(&added.to.path, added.to.line, &mut found);
            let above = self.included.iter().filter(|own| own.router == added.to);
            front.extend(above.map(|own| &own.call));
        }
        found
    }

    fn dependencies(&self, path: &str, line: u32, found: &mut BTreeSet<Id>) {
        let Some(file) = self.code.file(path) else {
            return;
        };
        for (scope, call) in self.calls.at(file, line) {
            let list = call.of("dependencies").map_or_else(Vec::new, Ex::inner);
            for ex in list {
                found.extend(self.reach.given_by(ex, *scope));
            }
        }
    }
}
