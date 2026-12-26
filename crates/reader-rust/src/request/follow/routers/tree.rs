//! The router of a step as a small tree: routes, prefixes and the routers
//! of other functions, with what each call gives them.

use std::rc::Rc;

use crate::request::outline::At;

/// How many routers a place of a tuple can pass.
const DEEP: usize = 8;

/// A router.
#[derive(Debug)]
pub(super) enum Router {
    /// A call of `.route` or `.fallback` in a function.
    Route(usize, At),
    /// The router that a function gets: the number of its parameter.
    Given(usize),
    Join(Vec<Rc<Router>>),
    /// The routers in the places of a tuple.
    Tuple(Vec<Option<Rc<Router>>>),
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

/// The router in one place of a tuple; a router that is not in a tuple
/// stays the same.
pub(super) fn in_place(router: &Rc<Router>, place: usize) -> Option<Rc<Router>> {
    picked(router, place, DEEP)
}

fn picked(router: &Rc<Router>, place: usize, deep: usize) -> Option<Rc<Router>> {
    let Some(deep) = deep.checked_sub(1) else {
        return Some(Rc::clone(router));
    };
    match router.as_ref() {
        Router::Tuple(all) => all.get(place).cloned().flatten(),
        Router::Join(all) => {
            let own: Vec<_> = all.iter().map(|one| picked(one, place, deep)).collect();
            let same = |(own, one): (&Option<Rc<Router>>, _)| {
                own.as_ref().is_some_and(|own| Rc::ptr_eq(own, one))
            };
            if own.iter().zip(all).all(same) {
                return Some(Rc::clone(router));
            }
            joined(own.into_iter().flatten().collect())
        }
        Router::Of(function, inner, args) => {
            let own = picked(inner, place, deep)?;
            if Rc::ptr_eq(&own, inner) {
                return Some(Rc::clone(router));
            }
            Some(Rc::new(Router::Of(*function, own, args.clone())))
        }
        _ => Some(Rc::clone(router)),
    }
}
