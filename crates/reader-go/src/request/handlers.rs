//! The function that answers a route (33e, "The routes"): through the
//! functions around it, a function that makes it, and a type with
//! `ServeHTTP`.

use super::index::{Member, Ty};
use super::outline::{At, Call, Step, TypeKind, TypeText};
use super::values::{Value, Values};

/// A function, or a function literal of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct Unit {
    pub function: usize,
    pub closure: Option<u32>,
}

/// What answers a route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Answer {
    pub unit: Unit,
    /// The functions that the code of the route puts around it.
    pub around: Vec<Unit>,
}

/// The most functions around one handler.
const DEEPEST: usize = 16;

fn plain(function: usize) -> Answer {
    Answer {
        unit: Unit {
            function,
            closure: None,
        },
        around: Vec::new(),
    }
}

impl Values<'_, '_> {
    /// What answers the requests of a handler.
    pub(super) fn answer(&self, function: usize, at: At) -> Option<Answer> {
        self.answers(function, at, 0)
    }

    fn answers(&self, function: usize, at: At, depth: usize) -> Option<Answer> {
        if depth > DEEPEST {
            return None;
        }
        let key = (function, at);
        if let Some(own) = self.answers.borrow().get(&key) {
            return own.clone();
        }
        self.answers.borrow_mut().insert(key, None);
        let own = self.read_answer(function, at, depth);
        self.answers.borrow_mut().insert(key, own.clone());
        own
    }

    fn read_answer(&self, function: usize, at: At, depth: usize) -> Option<Answer> {
        match self.value(function, at) {
            Value::Function(own) => return Some(plain(own)),
            Value::Closure(function, closure) => {
                let mut answer = plain(function);
                answer.unit.closure = Some(closure);
                return Some(answer);
            }
            own @ Value::Interface(..) => {
                return match self.functions(&own)[..] {
                    [(own, _)] => Some(plain(own)),
                    _ => None,
                };
            }
            _ => {}
        }
        match self.index.step(function, at)? {
            Step::Variable(own) => own
                .iter()
                .find_map(|own| self.answers(function, *own, depth + 1)),
            Step::Call(call) => self.called(function, at, call, depth),
            Step::Name(_) | Step::Select(..) => match self.global(function, at) {
                Some((function, at)) => self.answers(function, at, depth + 1),
                None => self.serves(function, at),
            },
            _ => self.serves(function, at),
        }
    }

    /// The method `ServeHTTP` of the type of a value.
    fn serves(&self, function: usize, at: At) -> Option<Answer> {
        match self.index.member(&self.ty(function, at)?, "ServeHTTP")? {
            Member::Method(own) => Some(plain(own)),
            _ => None,
        }
    }

    fn called(&self, function: usize, at: At, call: &Call, depth: usize) -> Option<Answer> {
        let inside = |only_code: bool| {
            let args = call.args.iter().enumerate();
            let mut args = args.filter_map(|(number, arg)| Some((number, (*arg)?)));
            let is_code = |(number, arg): &(usize, At)| {
                !only_code
                    || self.takes_handler(function, call, *number)
                    || matches!(
                        self.value(function, *arg),
                        Value::Function(_) | Value::Closure(..)
                    )
                    || self.is_made_handler(function, *arg)
            };
            args.find_map(|own| is_code(&own).then(|| self.answers(function, own.1, depth + 1))?)
        };
        let around = match self.value(function, call.callee) {
            Value::Function(function) => Unit {
                function,
                closure: None,
            },
            Value::Closure(function, closure) => Unit {
                function,
                closure: Some(closure),
            },
            // `http.HandlerFunc(f)`, or a function of a library around it.
            Value::TypeName(_) => {
                return self
                    .serves(function, at)
                    .filter(|_| call.args.is_empty())
                    .or_else(|| inside(false));
            }
            // `requireUser(store)(h.list)`.
            _ => match self.index.step(function, call.callee) {
                Some(Step::Call(maker)) => match self.value(function, maker.callee) {
                    Value::Function(function) => Unit {
                        function,
                        closure: None,
                    },
                    _ => return inside(false),
                },
                _ => return inside(false),
            },
        };
        // `requireUser(h.list)`: the function runs before the handler.
        if let Some(mut answer) = inside(true) {
            answer.around.push(around);
            return Some(answer);
        }
        // `h.list()` makes the handler.
        let mut answer = plain(around.function);
        answer.unit.closure = around.closure;
        if around.closure.is_none() {
            let source = &self.index.functions[around.function];
            let result = source.item.results.first()?;
            if let Some(ty @ Ty::Own(_)) = self.index.ty(result, source.file)
                && let Some(Member::Method(own)) = self.index.member(&ty, "ServeHTTP")
            {
                return Some(plain(own));
            }
            // A function that gives a value with `ServeHTTP` as `http.Handler`.
            let mut gives = source.item.gives.iter();
            let given = gives.find_map(|own| self.serves(around.function, *own));
            if let Some(given) = given {
                return Some(given);
            }
        }
        Some(answer)
    }

    /// True when a function takes a handler in this place.
    fn takes_handler(&self, function: usize, call: &Call, number: usize) -> bool {
        let parameters = match self.value(function, call.callee) {
            Value::Function(own) => &self.index.functions[own].item.parameters,
            Value::Closure(own, closure) => {
                let closures = &self.index.functions[own].item.closures;
                match closures.get(closure as usize) {
                    Some(own) => &own.parameters,
                    None => return false,
                }
            }
            _ => return false,
        };
        match parameters.get(number) {
            Some(TypeText::Of(_, name)) => matches!(name.as_str(), "Handler" | "HandlerFunc"),
            Some(TypeText::Function(_)) => true,
            _ => false,
        }
    }

    /// True for a call or a variable that is a handler by its type.
    fn is_made_handler(&self, function: usize, at: At) -> bool {
        match self.ty(function, at) {
            Some(Ty::Function(_)) => true,
            Some(Ty::Lib(_, name)) => matches!(&*name, "Handler" | "HandlerFunc"),
            Some(Ty::Own(ty)) => {
                let kind = &self.index.types[ty].item.kind;
                matches!(kind, TypeKind::Of(TypeText::Function(_), _))
            }
            _ => false,
        }
    }
}
