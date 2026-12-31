//! The ways in (33k, D1140): the file that puts an address in an app, and the
//! programs of the repository that start this app.

use std::collections::{BTreeSet, HashMap, HashSet};

use ikarita_model::Once;

use super::code::{Bound, Code, Id, STEPS, Value};
use super::outline::{Bind, Call, Ex};
use crate::look::Object;
use crate::routes::web::{Kind, kind};
use crate::routes::{Added, Included};

/// Each call of the kept files, for the ones who look from a function back to
/// the code that calls it.
pub(super) struct Calls<'r> {
    /// The calls of each function, with the function that has the call.
    of: HashMap<Id, Vec<(Id, &'r Call)>>,
    /// The calls of a library, by its full name.
    pub lib: Vec<(String, Id, &'r Call)>,
    /// The calls of each line of a file.
    lines: HashMap<(usize, u32), Vec<(Id, &'r Call)>>,
}

impl<'r> Calls<'r> {
    pub(super) fn new(code: &Code<'r>) -> Self {
        let mut calls = Calls {
            of: HashMap::new(),
            lib: Vec::new(),
            lines: HashMap::new(),
        };
        for id in code.functions() {
            let own = code.function(id);
            // A decorator runs in the code around the function.
            let around = Id {
                file: id.file,
                at: own.around,
            };
            let runs = own.runs.iter().map(|ex| (id, ex));
            let decorators = own.decorators.iter().map(|ex| (around, ex));
            let mut front: Vec<(Id, &'r Ex)> = runs.chain(decorators).collect();
            while let Some((scope, ex)) = front.pop() {
                front.extend(ex.inner().into_iter().map(|ex| (scope, ex)));
                let Ex::Call(call) = ex else {
                    continue;
                };
                let line = calls.lines.entry((scope.file, call.line)).or_default();
                line.push((scope, &**call));
                match code.value(&call.callee, scope, 0) {
                    Some(Value::Function(to)) => {
                        calls.of.entry(to).or_default().push((scope, &**call));
                    }
                    Some(Value::Lib(name)) => calls.lib.push((name, scope, &**call)),
                    _ => {}
                }
            }
        }
        calls
    }

    pub(super) fn at(&self, file: usize, line: u32) -> &[(Id, &'r Call)] {
        self.lines.get(&(file, line)).map_or(&[], Vec::as_slice)
    }
}

pub(super) struct Ways<'c, 'r> {
    pub code: &'c Code<'r>,
    pub calls: &'c Calls<'r>,
    pub included: &'c [Included],
    /// The app of each App that has only one.
    pub only: HashMap<usize, Option<Object>>,
    /// The files that each expression of an app goes through, by its place.
    pub chains: Once<(usize, Id), Vec<usize>>,
}

/// True for the name of what makes an app.
fn is_app(name: &str) -> bool {
    name.rsplit('.').next() == Some("FastAPI")
}

/// Where a request to an address comes in.
#[derive(Debug, Default)]
pub(super) struct Way {
    /// The files that put the address in an app.
    pub files: BTreeSet<String>,
    /// The files of the routers on the way.
    pub through: BTreeSet<String>,
    /// The first app that holds it; none for a router in no app.
    pub app: Option<Object>,
    /// Each file that includes a router, with the file that has it.
    pub holds: BTreeSet<(String, String)>,
    /// The files of the apps and the routers that no other one includes.
    pub tops: BTreeSet<String>,
}

impl<'r> Ways<'_, 'r> {
    pub(super) fn way(&self, added: &Added) -> Way {
        let mut way = Way::default();
        // Each call one time: two routers can hold each other, and many ways
        // can go to one.
        let mut seen: Vec<&Added> = Vec::new();
        let mut front = vec![added];
        while let Some(added) = front.pop() {
            if !seen.contains(&added) {
                seen.push(added);
                let before = front.len();
                front.extend(self.climb(added, &mut way));
                front[before..].reverse();
            }
        }
        way
    }

    /// The calls that hold the router of a call, or else the way in.
    fn climb<'a>(&'a self, added: &Added, way: &mut Way) -> Vec<&'a Added> {
        way.through.insert(added.path.clone());
        let holds = self.included.iter().filter(|own| own.router == added.to);
        let holds: Vec<&Added> = holds.map(|own| &own.call).collect();
        let files = holds.iter();
        let files = files.map(|own| (own.path.clone(), added.to.path.clone()));
        way.holds.extend(files);
        let holders = match holds.is_empty() {
            true => self.holders_at(added),
            false => BTreeSet::new(),
        };
        // The file of the app or of the router, as the code that adds to it
        // says it.
        let mut own: BTreeSet<String> = holders
            .iter()
            .map(|file| self.code.paths[*file].to_owned())
            .collect();
        if own.is_empty() {
            own.insert(added.to.path.clone());
        }
        way.through.extend(own.iter().cloned());
        let adds = own.iter().map(|file| (file.clone(), added.path.clone()));
        way.holds.extend(adds);
        if holds.is_empty() {
            way.tops.extend(own.iter().cloned());
            way.files.extend(own);
            let look = self.code.look;
            let maker = look.maker(&added.to);
            let kind = maker.and_then(|call| kind(look, &added.to.path, call));
            if way.app.is_none() && kind == Some(Kind::FastApi) {
                way.app = Some(added.to.clone());
            } else if let Some(Some(app)) = self.only.get(&look.app(&added.to.path))
                && kind == Some(Kind::Router)
            {
                // A list of routers puts it in the one app that there is.
                way.files = BTreeSet::from([app.path.clone()]);
                way.app = Some(app.clone());
            }
        }
        holds
    }

    /// The files that hold the app or the router of a call.
    fn holders_at(&self, added: &Added) -> BTreeSet<usize> {
        let mut found = BTreeSet::new();
        let file = self.code.file(&added.path);
        for (scope, call) in file.map_or(&[][..], |file| self.calls.at(file, added.line)) {
            if let Ex::Field(on, _) = &call.callee
                && full(on).as_deref() == Some(&added.name)
            {
                self.holders(on, *scope, &mut found);
            }
        }
        found
    }

    fn holders(&self, ex: &'r Ex, scope: Id, found: &mut BTreeSet<usize>) {
        // Each expression one time: functions can give the app to each other.
        let mut seen = HashSet::new();
        let mut front = vec![(ex, scope)];
        while let Some((ex, scope)) = front.pop() {
            if !seen.insert((std::ptr::from_ref(ex), scope)) {
                continue;
            }
            match self.code.value(ex, scope, 0) {
                Some(Value::Bound(Bound {
                    value: Some(ex @ (Ex::Name(_) | Ex::Field(..))),
                    scope,
                    ..
                })) => front.push((ex, scope)),
                // The calls of the function say which app it gets.
                Some(Value::Parameter(function, place)) => {
                    let given = self.given(function, place).into_iter();
                    front.extend(given.map(|(scope, arg)| (arg, scope)));
                }
                Some(Value::Bound(Bound {
                    value: Some(_),
                    scope,
                    ..
                })) => {
                    found.insert(scope.file);
                }
                Some(_) => {
                    found.insert(scope.file);
                }
                None => {}
            }
        }
    }

    /// The arguments that the calls of a function give to one parameter.
    fn given(&self, function: Id, place: usize) -> Vec<(Id, &'r Ex)> {
        let own = self.code.function(function);
        let name = &own.parameters[place].name;
        // `self` is not in the call.
        let place = place.checked_sub(usize::from(own.class.is_some()));
        let calls = self.calls.of.get(&function).into_iter().flatten();
        calls
            .filter_map(|(scope, call)| {
                let arg = place.and_then(|place| call.args.get(place));
                Some((*scope, arg.or_else(|| call.of(name))?))
            })
            .collect()
    }

    /// The files that a value of an app goes through, from the program that
    /// starts it to the file that makes it; none for another value.
    pub(super) fn chain(&self, ex: &'r Ex, scope: Id, depth: usize) -> Option<Vec<usize>> {
        let key = (std::ptr::from_ref(ex) as usize, scope);
        self.chains.get(key, || {
            let value = self.code.value(ex, scope, 0)?;
            self.chain_of(&value, scope, depth)
        })
    }

    pub(super) fn chain_of(
        &self,
        value: &Value<'r>,
        scope: Id,
        depth: usize,
    ) -> Option<Vec<usize>> {
        if depth > STEPS {
            self.chains.stop();
            return None;
        }
        let deep = depth + 1;
        let any = |all: &mut dyn Iterator<Item = (&'r Ex, Id)>| {
            for (ex, scope) in all {
                let found = self.chain(ex, scope, deep);
                if found.is_some() {
                    return found;
                }
            }
            None
        };
        match value {
            Value::Made(name, ..) if is_app(name) => Some(vec![scope.file]),
            // `CORSMiddleware(app, …)`.
            Value::Made(_, call, scope) => any(&mut call.args.iter().map(|ex| (ex, *scope))),
            Value::Bound(Bound {
                value: Some(ex),
                scope,
                ..
            }) => {
                let mut files = self.chain(ex, *scope, deep)?;
                if files.first() != Some(&scope.file) {
                    files.insert(0, scope.file);
                }
                Some(files)
            }
            Value::Parameter(function, place) => {
                let given = self.given(*function, *place);
                any(&mut given.into_iter().map(|(scope, ex)| (ex, scope)))
            }
            Value::Result(id) | Value::Function(id) => {
                let gives = &self.code.function(*id).gives;
                any(&mut gives.iter().map(|ex| (ex, *id)))
            }
            // A class whose method makes the app.
            Value::Object(id) | Value::Class(id) => self.of_class(*id, scope, deep),
            _ => None,
        }
    }

    fn of_class(&self, class: Id, scope: Id, depth: usize) -> Option<Vec<usize>> {
        let own = self.code.class(class);
        let around = Id {
            file: class.file,
            at: own.around,
        };
        let is_base = |ex: &'r Ex| matches!(self.code.value(ex, around, 0), Some(Value::Lib(name)) if is_app(&name));
        if own.bases.iter().any(is_base) {
            return Some(vec![scope.file]);
        }
        let functions = &self.code.outlines[class.file].functions;
        let methods = functions.iter().enumerate();
        let methods = methods.filter(|(_, own)| own.class == Some(class.at));
        let mut values = methods.flat_map(|(at, method)| {
            let binds = method.binds.iter().filter_map(|(_, bind)| match bind {
                Bind::Value(Some(ex @ Ex::Call(_)), _) => Some(ex),
                _ => None,
            });
            let id = Id {
                file: class.file,
                at,
            };
            binds.map(move |ex| (ex, id))
        });
        let mut files = values.find_map(|(ex, id)| self.chain(ex, id, depth))?;
        if files.first() != Some(&class.file) {
            files.insert(0, class.file);
        }
        Some(files)
    }
}

/// `a.b.c` as the code writes it.
fn full(ex: &Ex) -> Option<String> {
    match ex {
        Ex::Name(name) => Some(name.clone()),
        Ex::Field(on, name) => Some(format!("{}.{name}", full(on)?)),
        _ => None,
    }
}
