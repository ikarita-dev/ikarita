//! The router of a step as a small tree: routes, prefixes and the routers
//! of other functions, with what each call gives them.

use std::rc::Rc;

use crate::request::outline::At;

/// A router.
#[derive(Debug)]
pub(super) enum Router {
    /// A call of `.route` or `.fallback` in a function.
    Route(usize, At),
    /// The router that a function gets: the number of its parameter.
    Given(usize),
    Join(Vec<Rc<Router>>),
    Nest(String, Rc<Router>),
    /// The router that a function gives, with what it gets.
    Of(usize, Rc<Router>, Args),
    /// The router that a method of a trait gives.
    Method(Method),
}

/// A call of a method of a trait: the type says which router it gives.
#[derive(Debug)]
pub(super) struct Method {
    /// The parameter with the value, when it is one.
    pub on: Option<usize>,
    pub of_trait: usize,
    pub name: String,
    pub args: Args,
}

/// What a call gives to a function, for each parameter.
#[derive(Clone, Debug, Default)]
pub(super) struct Args {
    pub routers: Vec<Option<Rc<Router>>>,
    pub types: Vec<Option<Typed>>,
}

/// The type of a value that a call gives.
#[derive(Clone, Copy, Debug)]
pub(super) enum Typed {
    Is(usize),
    /// The one of this parameter of the function with the call.
    Parameter(usize),
}

/// One router of the ones in the list.
pub(super) fn joined(mut all: Vec<Rc<Router>>) -> Option<Rc<Router>> {
    match all.len() {
        0 | 1 => all.pop(),
        _ => Some(Rc::new(Router::Join(all))),
    }
}
