use super::django::{At, Walk};
use crate::entries::{PATH_NOT_FIXED, entry};
use crate::look::Look;
use crate::parse::{Named, Set};
use crate::resolve::{Module, Spot};

/// A list of routes that the walk is in.
pub(super) struct Open {
    pub path: String,
    pub name: String,
    pub line: u32,
    /// True for a value in an `if`: the value before it can stay too.
    pub choice: bool,
    /// The start of the path outside the list.
    pub prefix: String,
}

/// The values that a name has before a line: the last one outside each `if`,
/// and what the code adds or puts in its place after it. The second is false
/// when no such value is there.
pub(super) fn standing<'f>(sets: &[&'f Set], before: u32) -> (Vec<&'f Set>, bool) {
    let mut found: Vec<&Set> = sets.iter().filter(|s| s.line < before).copied().collect();
    let start = found.iter().rposition(|set| !set.choice && !set.add);
    if let Some(start) = start {
        found.drain(..start);
    }
    (found, start.is_some())
}

/// The list of another file that an import gives with the same name:
/// `from base.urls import urlpatterns`, or `import *`.
pub(super) fn imported(look: &Look<'_>, path: &str, name: &str) -> Option<Spot> {
    let file = look.file(path)?;
    let app = look.app(path);
    let gives = |at: usize| {
        let import = file.imports.get(at)?;
        let (module, _) = look.search.modules.module(app, path, import)?;
        let Module::File(to) = module else {
            return None;
        };
        let spot = look.search.name(app, &to, name, 0)?;
        (spot.name.is_some() && spot.path != path).then_some(spot)
    };
    let named = (0..file.imports.len()).rev().find_map(|at| {
        let own =
            matches!(&file.imports[at].named, Named::Names(names) if names.iter().any(|n| n == name));
        own.then(|| gives(at)).flatten()
    });
    named.or_else(|| file.stars.iter().rev().find_map(|at| gives(*at)))
}

impl Walk<'_, '_, '_> {
    /// The values of one name of a file before a line; false when it has none.
    pub(super) fn values(&mut self, at: At<'_>, path: &str, name: &str, before: u32) -> bool {
        let sets = self.look.file(path).map_or(&[][..], |file| &file.web.sets);
        let own: Vec<_> = sets.iter().filter(|set| set.name == name).collect();
        let (values, whole) = standing(&own, before);
        if name == "urlpatterns" {
            self.seen.insert(path.to_owned());
        }
        // `from base.urls import urlpatterns`, then `urlpatterns += [...]`.
        let mut given = false;
        if !whole && let Some(spot) = imported(self.look, path, name) {
            let name = spot.name.as_deref().unwrap_or(name);
            given = self.values(at, &spot.path, name, u32::MAX);
        }
        for set in &values {
            let known =
                |open: &Open| open.path == path && open.name == name && open.line == set.line;
            if self.open.iter().any(known) {
                continue;
            }
            self.open.push(Open {
                path: path.to_owned(),
                name: name.to_owned(),
                line: set.line,
                choice: set.choice && !set.add,
                prefix: at.prefix.to_owned(),
            });
            let next = At {
                path,
                line: set.line,
                ..at
            };
            self.list(next, &set.value);
            self.open.pop();
        }
        given || !values.is_empty()
    }

    /// The lists with a name; false when no kept file has one.
    pub(super) fn named(&mut self, at: At<'_>, name: &str) -> bool {
        if let Some(open) = self.open.last()
            && open.path == at.path
            && open.name == name
        {
            // `if X: urlpatterns = [path(X, include(urlpatterns))]`: the
            // same routes, below a start that a setting gives.
            if open.choice {
                if open.prefix != at.prefix {
                    let entry = entry(PATH_NOT_FIXED, Some(at.place()));
                    self.drawn.entries.push(entry);
                }
                return true;
            }
            let line = open.line;
            return self.values(at, at.path, name, line);
        }
        let Some((to, name, _)) = self.look.sets(at.path, name) else {
            return false;
        };
        let before = if to == at.path { at.line } else { u32::MAX };
        self.values(at, &to, &name, before) || self.values(at, &to, &name, u32::MAX)
    }
}
