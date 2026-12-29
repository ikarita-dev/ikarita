use ikarita_model::Place;

use crate::apps::PyFiles;
use crate::parse::{Call, Class, Expr, Function, HOLE, PyFile, Set};
use crate::resolve::{Search, Spot};
use crate::run::Run;

/// The most names that one value goes through.
const STEPS: usize = 12;

/// An object that the code makes: its file, and the line of its `=`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Object {
    pub path: String,
    pub name: String,
    pub line: u32,
}

/// Looks up the values, the objects, the functions and the classes that the
/// text of the code names (32f).
pub(crate) struct Look<'r> {
    pub search: Search<'r>,
    pub files: &'r PyFiles,
    pub run: &'r Run,
}

/// The value of a name at a line: the last one before it. A value outside
/// each `if` wins over one inside.
fn pick<'f>(sets: &[&'f Set], line: u32) -> Option<&'f Set> {
    let of = |choice: bool| {
        let mut list = sets
            .iter()
            .filter(move |set| set.choice == choice && !set.add);
        list.clone()
            .rfind(|set| set.line <= line)
            .or_else(|| list.next())
            .copied()
    };
    of(false).or_else(|| of(true))
}

impl<'r> Look<'r> {
    pub(crate) fn file(&self, path: &str) -> Option<&'r PyFile> {
        self.files.code(path)
    }

    pub(crate) fn app(&self, path: &str) -> usize {
        self.run.plan.get(path).map_or(0, |code| code.app)
    }

    /// The file and the name of an item that the code of `path` names.
    pub(crate) fn find(&self, path: &str, full: &str) -> Option<Spot> {
        self.search.find(self.app(path), path, full)
    }

    /// What a name of the file `path` gives: its own item, a module inside
    /// it, or the item of another file.
    pub(crate) fn member(&self, path: &str, name: &str) -> Option<Spot> {
        self.search.name(self.app(path), path, name, 0)
    }

    /// The file and the name of an item that a string of `path` names.
    pub(crate) fn absolute(&self, path: &str, full: &str) -> Option<Spot> {
        self.search.absolute(self.app(path), path, full)
    }

    /// The values of a name: of the file itself, else of the file that
    /// gives the name.
    pub(crate) fn sets(&self, path: &str, full: &str) -> Option<(String, String, Vec<&'r Set>)> {
        let of = |path: &str, name: &str| -> Vec<&'r Set> {
            self.file(path).map_or_else(Vec::new, |file| {
                let sets = file.web.sets.iter();
                sets.filter(|set| set.name == name).collect()
            })
        };
        let own = of(path, full);
        if !own.is_empty() {
            return Some((path.to_owned(), full.to_owned(), own));
        }
        let spot = self.find(path, full)?;
        let name = spot.name?;
        let found = of(&spot.path, &name);
        (!found.is_empty()).then_some((spot.path, name, found))
    }

    /// The value of a name, with its file.
    pub(crate) fn value(&self, path: &str, full: &str, line: u32) -> Option<(String, &'r Set)> {
        let (to, _, sets) = self.sets(path, full)?;
        let line = if to == path { line } else { u32::MAX };
        Some((to, pick(&sets, line)?))
    }

    /// The class of a name.
    pub(crate) fn class(&self, path: &str, full: &str) -> Option<(String, &'r Class)> {
        let spot = self.find(path, full)?;
        let name = spot.name?;
        let file = self.file(&spot.path)?;
        let class = file.classes.iter().find(|class| class.name == name)?;
        Some((spot.path, class))
    }

    /// The function of a name.
    pub(crate) fn function(&self, path: &str, full: &str) -> Option<(String, &'r Function)> {
        let spot = self.find(path, full)?;
        let name = spot.name?;
        let list = &self.file(&spot.path)?.web.functions;
        let function = list.iter().rfind(|function| function.name == name)?;
        Some((spot.path, function))
    }

    /// The last name of the class or the function that a base goes back to
    /// outside the repository: `DefaultRouter` for a class of the app whose
    /// base is that one.
    pub(crate) fn roots(&self, path: &str, full: &str) -> Vec<String> {
        let mut todo = vec![(path.to_owned(), full.to_owned())];
        let mut found = Vec::new();
        for _ in 0..STEPS {
            let Some((from, full)) = todo.pop() else {
                break;
            };
            if let Some((path, class)) = self.class(&from, &full) {
                let bases = class.bases.iter().rev();
                todo.extend(bases.map(|base| (path.clone(), base.clone())));
            } else {
                found.push(full);
            }
        }
        found
    }

    /// The text of an expression, with `…` for each part that is not fixed.
    pub(crate) fn text(&self, path: &str, expr: &Expr, line: u32) -> String {
        self.text_in(path, expr, line, STEPS)
    }

    fn text_in(&self, path: &str, expr: &Expr, line: u32, left: usize) -> String {
        let hole = || HOLE.to_string();
        let Some(left) = left.checked_sub(1) else {
            return hole();
        };
        match expr {
            Expr::Text(text) => text.clone(),
            Expr::Join(parts) => parts
                .iter()
                .map(|part| self.text_in(path, part, line, left))
                .collect(),
            Expr::Name(name) => {
                if let Some((to, set)) = self.value(path, name, line) {
                    // `x = x + "a"` ends at the line before.
                    return self.text_in(&to, &set.value, set.line.saturating_sub(1), left);
                }
                self.field(path, name, line, left).unwrap_or_else(hole)
            }
            // A function of the app puts something before a text.
            Expr::Call(call) => {
                let end = || {
                    let (_, function) = self.function(path, &call.name)?;
                    let given = call.args.get(function.end?)?;
                    let text = self.text_in(path, given, line, left);
                    Some(format!("{HOLE}{text}").replace("……", "…"))
                };
                end().unwrap_or_else(hole)
            }
            _ => hole(),
        }
    }

    /// The fixed text of a field: `Settings.API`, or `settings.API` of
    /// `settings = Settings()`.
    fn field(&self, path: &str, full: &str, line: u32, left: usize) -> Option<String> {
        let (object, name) = full.rsplit_once('.')?;
        let (mut from, mut class) = match self.class(path, object) {
            Some(found) => found,
            None => {
                let (to, set) = self.value(path, object, line)?;
                let Expr::Call(call) = &set.value else {
                    return None;
                };
                self.class(&to, &call.name)?
            }
        };
        for _ in 0..STEPS {
            if let Some((_, value)) = class.fields.iter().find(|(field, _)| field == name) {
                return Some(self.text_in(&from, value, u32::MAX, left));
            }
            let next = class.bases.iter().find_map(|base| self.class(&from, base));
            (from, class) = next?;
        }
        None
    }

    /// The objects that an expression names: a name, a list that a `for`
    /// goes through, or a function of the app that makes one. `is` says if
    /// a call makes such an object.
    pub(crate) fn objects(
        &self,
        path: &str,
        expr: &Expr,
        line: u32,
        is: &dyn Fn(&str, &Call) -> bool,
    ) -> Vec<Object> {
        let mut found = Vec::new();
        self.objects_in(path, expr, line, is, STEPS, &mut found);
        found
    }

    fn objects_in(
        &self,
        path: &str,
        expr: &Expr,
        line: u32,
        is: &dyn Fn(&str, &Call) -> bool,
        left: usize,
        found: &mut Vec<Object>,
    ) {
        let Some(left) = left.checked_sub(1) else {
            return;
        };
        match expr {
            Expr::Name(name) => {
                let Some((to, own, sets)) = self.sets(path, name) else {
                    return;
                };
                let at = if to == path { line } else { u32::MAX };
                let Some(set) = pick(&sets, at) else {
                    return;
                };
                match &set.value {
                    Expr::Call(call) if is(&to, call) => found.push(Object {
                        path: to,
                        name: own,
                        line: set.line,
                    }),
                    value => {
                        let line = set.line.saturating_sub(1);
                        self.objects_in(&to, value, line, is, left, found);
                    }
                }
            }
            Expr::Each(inner) => {
                for item in inner.items() {
                    self.objects_in(path, item, line, is, left, found);
                }
            }
            Expr::Call(call) => found.extend(self.made_by(path, call, is)),
            _ => {}
        }
    }

    /// The object that a function of the app makes: `app = create_app()`.
    fn made_by(&self, path: &str, call: &Call, is: &dyn Fn(&str, &Call) -> bool) -> Option<Object> {
        let (to, function) = self.function(path, &call.name)?;
        let web = &self.file(&to)?.web;
        let end = web
            .functions
            .iter()
            .map(|next| next.line)
            .filter(|line| *line > function.line)
            .min()
            .unwrap_or(u32::MAX);
        let set = web.sets.iter().find(|set| {
            (function.line..end).contains(&set.line)
                && matches!(&set.value, Expr::Call(call) if is(&to, call))
        })?;
        Some(Object {
            path: to,
            name: set.name.clone(),
            line: set.line,
        })
    }

    /// The call that makes an object.
    pub(crate) fn maker(&self, object: &Object) -> Option<&'r Call> {
        let sets = &self.file(&object.path)?.web.sets;
        sets.iter()
            .find(|set| set.line == object.line && set.name == object.name)
            .and_then(|set| match &set.value {
                Expr::Call(call) => Some(&**call),
                _ => None,
            })
    }

    /// The function or the class that answers a route, and its line.
    pub(crate) fn code(&self, path: &str, full: &str) -> Option<Place> {
        if let Some((to, function)) = self.function(path, full) {
            return Some(Place::line(&to, function.line));
        }
        let (to, class) = self.class(path, full)?;
        Some(Place::line(&to, class.line))
    }
}
