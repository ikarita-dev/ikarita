//! The handler of each method of a route: `get(list).post(books::add)`,
//! `on(MethodFilter::GET, list)`, a closure, or a function that gives the
//! method router.

use super::Routers;
use crate::request::follow::values::Value;
use crate::request::outline::{At, MethodCall, Step};
use crate::request::words::verb;

/// How many functions a method router can pass.
const DEEP: usize = 8;

/// The function that answers a route.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Answer {
    pub function: usize,
    pub closure: bool,
}

/// The word of a method, with the function that answers it.
type Method = (&'static str, Option<Answer>);

/// What a function puts in a method router: a handler, or the parameter
/// with this number (`fn pages<H>(handler: H) -> MethodRouter`).
#[derive(Clone, Copy)]
enum Target {
    Function(Answer),
    Parameter(usize),
}

type Targets = Vec<(&'static str, Option<Target>)>;

impl Routers<'_, '_> {
    /// The methods of a method router; `None` when the code of the router
    /// is not known.
    pub(super) fn methods(&self, function: usize, at: At) -> Option<Vec<Method>> {
        let mut found = Vec::new();
        let known = self.chain(function, at, DEEP, &mut found);
        let found = found.into_iter().map(|(word, target)| match target {
            Some(Target::Function(answer)) => (word, Some(answer)),
            _ => (word, None),
        });
        known.then(|| found.collect())
    }

    /// True for a `.fallback` that is not one of a router: the one of a
    /// method router, or of a type with another name, as `ServeDir`.
    pub(super) fn is_other(&self, function: usize, call: &MethodCall) -> bool {
        let Some(on) = call.on else {
            return false;
        };
        let steps = &self.follower.index.functions[function].item.steps;
        let mut at = on;
        while let Some(Step::Method(call)) = steps.get(at as usize) {
            let Some(on) = call.on else {
                return false;
            };
            at = on;
        }
        let of_type = if let Some(Step::Call(to, ..)) = steps.get(at as usize)
            && let Some(Step::Path(names)) = steps.get(*to as usize)
            && let [.., ty, _] = names.as_slice()
        {
            ty.starts_with(char::is_uppercase) && !ty.ends_with("Router")
        } else {
            false
        };
        of_type || self.methods(function, on).is_some()
    }

    fn chain(&self, function: usize, mut at: At, deep: usize, found: &mut Targets) -> bool {
        let steps = &self.follower.index.functions[function].item.steps;
        let followed = self.follower.follow(function);
        // From the last method of the chain to its start.
        let mut later = Vec::new();
        loop {
            match steps.get(at as usize) {
                Some(Step::Method(call)) => {
                    let first = call.args.first().copied().flatten();
                    if let Some(word) = verb(&call.name) {
                        later.push((word, self.target(function, first)));
                    } else if call.name == "on" {
                        let Some(word) = filter(steps, first) else {
                            return false;
                        };
                        let answer = call.args.get(1).copied().flatten();
                        later.push((word, self.target(function, answer)));
                    }
                    // `get(list).fallback(other)`: each other method.
                    if call.name == "fallback" {
                        later.push(("ANY", self.target(function, first)));
                    }
                    let Some(on) = call.on else {
                        return false;
                    };
                    at = on;
                }
                Some(Step::Call(to, args, _)) => {
                    if let Some(Value::Function(own)) = followed.0.get(*to as usize) {
                        let gives = self.follower.index.functions[*own].item.gives.first();
                        let (Some(gives), Some(deep)) = (gives, deep.checked_sub(1)) else {
                            return false;
                        };
                        let mut inner = Targets::new();
                        if !self.chain(*own, *gives, deep, &mut inner) {
                            return false;
                        }
                        // The handler that this function gives to the other.
                        found.extend(inner.into_iter().map(|(word, target)| match target {
                            Some(Target::Parameter(number)) => {
                                let at = args.get(number).copied().flatten();
                                (word, self.target(function, at))
                            }
                            target => (word, target),
                        }));
                        break;
                    }
                    let Some(Step::Path(names)) = steps.get(*to as usize) else {
                        return false;
                    };
                    let last = names.last().map(String::as_str).unwrap_or_default();
                    let first = args.first().copied().flatten();
                    let (word, answer) = match verb(last) {
                        Some(word) => (Some(word), first),
                        None if last == "on" => {
                            (filter(steps, first), args.get(1).copied().flatten())
                        }
                        None => (None, None),
                    };
                    let Some(word) = word else {
                        return false;
                    };
                    later.push((word, self.target(function, answer)));
                    break;
                }
                _ => return false,
            }
        }
        found.extend(later.into_iter().rev());
        true
    }

    /// The function that a step names: also with a layer around it.
    pub(super) fn answer(&self, function: usize, at: Option<At>) -> Option<Answer> {
        match self.target(function, at)? {
            Target::Function(answer) => Some(answer),
            Target::Parameter(_) => None,
        }
    }

    fn target(&self, function: usize, at: Option<At>) -> Option<Target> {
        let item = self.follower.index.functions[function].item;
        let steps = &item.steps;
        let followed = self.follower.follow(function);
        let mut at = at?;
        loop {
            if let Some(number) = item.parameters.iter().position(|own| *own == Some(at)) {
                return Some(Target::Parameter(number));
            }
            match steps.get(at as usize)? {
                Step::Path(_) => {
                    let Value::Function(own) = followed.0.get(at as usize)? else {
                        return None;
                    };
                    return Some(Target::Function(Answer {
                        function: *own,
                        closure: false,
                    }));
                }
                Step::Closure(number) => {
                    let first = self.follower.index.first.get(function)?;
                    return Some(Target::Function(Answer {
                        function: first + number,
                        closure: true,
                    }));
                }
                Step::Method(call) => at = call.on?,
                Step::Call(_, args, _) => at = args.iter().copied().flatten().next()?,
                _ => return None,
            }
        }
    }
}

/// The word of `MethodFilter::GET`.
fn filter(steps: &[Step], at: Option<At>) -> Option<&'static str> {
    let Some(Step::Path(names)) = steps.get(at? as usize) else {
        return None;
    };
    verb(&names.last()?.to_ascii_lowercase())
}
