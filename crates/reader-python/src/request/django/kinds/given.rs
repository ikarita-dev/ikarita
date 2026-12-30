//! The kind of a parameter: its written type, else what each caller gives.

use std::collections::HashMap;

use super::super::classes::Own;
use super::{Kind, Kinds};
use crate::request::code::{Id, Value};
use crate::request::outline::{Bind, Call, Ex};

impl<'r> Kinds<'_, 'r> {
    pub(super) fn parameter(
        &self,
        function: Id,
        place: usize,
        object: Option<Own>,
        depth: usize,
    ) -> Option<Kind> {
        let own = &self.code.function(function).parameters[place];
        if let Some(of) = &own.of {
            return self.written(of, function, None, 0);
        }
        // The first value of a view.
        if own.name == "request" {
            return self.is_django(function.file).then_some(Kind::Request);
        }
        if let Some(found) = self.handed(function, place, object) {
            return Some(found);
        }
        let key = (function, place);
        if let Some(known) = self.given.borrow().get(&key) {
            return *known;
        }
        self.given.borrow_mut().insert(key, None);
        let found = self.agreed(function, place, depth);
        self.given.borrow_mut().insert(key, found);
        found
    }

    /// True for a file whose requests are not the ones of FastAPI.
    fn is_django(&self, file: usize) -> bool {
        let functions = self.code.outlines[file].functions.iter();
        let mut binds = functions.flat_map(|own| &own.binds);
        !binds.any(|(_, bind)| {
            matches!(bind, Bind::Import(full)
                if ["fastapi", "starlette"].contains(&full.split('.').next().unwrap_or_default()))
        })
    }

    /// The kind that all the callers give; none when two of them do not agree.
    fn agreed(&self, function: Id, place: usize, depth: usize) -> Option<Kind> {
        let own = self.code.function(function);
        let last = |name: &'r str| name.rsplit('.').next().unwrap_or_default();
        let class = own.class.map(|at| Id {
            file: function.file,
            at,
        });
        // `Notifier(check)` runs `__init__`.
        let called = match (last(&own.name), class) {
            ("__init__", Some(class)) => last(&self.code.class(class).name),
            (name, _) => name,
        };
        let first = own.parameters.first().map(|own| own.name.as_str());
        let has_self = class.is_some() && matches!(first, Some("self" | "cls"));
        let at = place.checked_sub(usize::from(has_self))?;
        let mut found = None;
        for (scope, call) in self.calls().get(called).into_iter().flatten() {
            let arg = call.args.get(at);
            let arg = arg.or_else(|| call.of(&own.parameters[place].name));
            // Without it, the function has a value of its own.
            let Some(arg) = arg.filter(|_| self.runs(call, *scope, function, depth)) else {
                continue;
            };
            // One caller that the map cannot read can give another kind.
            let kind = self.deep(arg, *scope, None, depth + 1)?;
            if found.is_some_and(|known| known != kind) {
                return None;
            }
            found = Some(kind);
        }
        found
    }

    fn runs(&self, call: &'r Call, scope: Id, function: Id, depth: usize) -> bool {
        if let Some((to, _)) = self.answers(call, scope, None, depth + 1) {
            return to == function;
        }
        match self.code.value(&call.callee, scope, 0) {
            Some(Value::Class(class)) => {
                self.classes.method(self.code, class, "__init__") == Some(function)
            }
            _ => false,
        }
    }

    /// Each call of the code by the last name that it calls.
    pub(in crate::request::django) fn calls(&self) -> &HashMap<&'r str, Vec<(Id, &'r Call)>> {
        self.calls.get_or_init(|| {
            let mut found: HashMap<&'r str, Vec<(Id, &'r Call)>> = HashMap::new();
            for id in self.code.functions() {
                let mut front: Vec<&'r Ex> = self.code.function(id).runs.iter().collect();
                while let Some(ex) = front.pop() {
                    front.extend(ex.inner());
                    if let Ex::Call(call) = ex {
                        let own = found.entry(call.callee.last()).or_default();
                        own.push((id, call));
                    }
                }
            }
            found
        })
    }
}
