//! The path of one request from its route to each file that it uses (33b, "Release C"): the steps that a reader gives, which the core follows back from a file to the routes.

use crate::map::Place;
use crate::stable_name::StableName;

/// A place that a request passes: a file, or one method of it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stop {
    pub path: String,
    /// The method; no text for the code of the file in no method; `None`
    /// for the whole file.
    pub member: Option<String>,
}

impl Stop {
    /// The whole file.
    #[must_use]
    pub fn file(path: &str) -> Self {
        Stop {
            path: path.to_owned(),
            member: None,
        }
    }

    /// One method of a file, or its code in no method.
    #[must_use]
    pub fn member(path: &str, member: &str) -> Self {
        Stop {
            path: path.to_owned(),
            member: Some(member.to_owned()),
        }
    }
}

/// One step: a request that passes `from` also passes `to`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepFact {
    pub from: Stop,
    pub to: Stop,
    /// False when the code does not say that each such request does.
    pub sure: bool,
}

/// The ways of a request that a reader does not follow in an App: a person
/// who reads the addresses of a file must know that one can be missing.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NotFollowed {
    pub app: StableName,
    /// The end of the paths of the code that it is about: `.php`.
    pub ending: String,
    /// One sentence for the page and the committed map.
    pub text: String,
}

/// One route with the first place of its path.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RouteStart {
    /// The part that has the route as an entry point, and its label there.
    pub owner: StableName,
    pub label: String,
    /// The place in the file of the routes.
    pub place: Place,
    /// The file that joins the routers down to this route: where a request
    /// comes in (33d).
    pub way_in: String,
    /// The other files whose routers the route passes: a change of one can
    /// change its address.
    pub through: Vec<String>,
    /// The code that answers, or the page of a route with no code.
    pub to: Option<Stop>,
}
