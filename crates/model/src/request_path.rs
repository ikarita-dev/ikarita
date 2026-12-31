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

/// The end of the name of a member that is a group: a list of files to check
/// passes each step of it, the way of one address does not (35c). So a page
/// that only asks who is there does not say that it sends the e-mails of the
/// sign-in. No name of code and no address has this sign.
pub const GROUP: &str = "\u{2026}";

impl Stop {
    /// The group of a member.
    #[must_use]
    pub fn group(&self) -> Self {
        let member = self.member.as_deref().unwrap_or_default();
        Stop::member(&self.path, &format!("{member}{GROUP}"))
    }

    /// True for a file, for its code in no method and for a group.
    #[must_use]
    pub fn is_whole(&self) -> bool {
        let member = self.member.as_deref();
        member.is_none_or(|own| own.is_empty() || own.ends_with(GROUP))
    }
}

/// Code on the way asks other code that has its own way (35c): an address, a
/// server action, or a function in the options of a library.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskFact {
    pub from: Stop,
    /// The first place of an address, or a function of `functions`.
    pub to: Stop,
    pub sure: bool,
    /// The call.
    pub place: Place,
    /// The sentence of a library that runs the function by itself, with `{}`
    /// for the name of the function.
    pub through: Option<String>,
}

/// Where the way of an address says a gap (35c).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GapKind {
    /// At each step that has it.
    Each,
    /// One time, at the first step that has it.
    Once,
    /// The text is the name of a package outside the repository: the end of
    /// the way has one line for all of them.
    Package,
}

/// A place where the way of an address has a gap (35c).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GapFact {
    pub from: Stop,
    pub place: Place,
    /// One sentence for a person.
    pub text: String,
    pub kind: GapKind,
    /// The packages that the code uses here: it is a gap only when one of
    /// them uses something outside. Empty for a gap of another kind.
    pub packages: Vec<StableName>,
}

/// The function that uses what an import takes: the import is the place where
/// the map finds a service (35c).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImportUse {
    pub import: Place,
    pub from: Stop,
    /// False when the code can give another address to the library, and none
    /// when it always does: it never calls the service.
    pub sure: Option<bool>,
    pub line: u32,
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
    /// The routes of the App that the reader knows it does not read.
    pub gaps: Vec<RouteGap>,
    /// What the reader does not read of the tables of the App, in words for
    /// the line under the picture: `the tables of SQLModel are not read yet`.
    pub unread: Vec<String>,
}

impl NotFollowed {
    /// One sentence for each thing in `unread`: `In this app, the tables of
    /// SQLModel are not read yet.`
    #[must_use]
    pub fn unread_in(&self, place: &str) -> Vec<String> {
        let all = self.unread.iter();
        all.map(|own| format!("In {place}, {own}.")).collect()
    }
}

/// Routes that a reader does not read, so that a person never believes a
/// number of URLs without them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RouteGap {
    /// The router libraries of the App whose form the reader does not read.
    Libraries(Vec<String>),
    /// A route call that the reader does not know.
    Call,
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

/// One file that hands an address on to the next one, on the way from the way
/// in to the file with the route (33i): `urls.py` includes `shop/urls.py`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoutePass {
    pub from: String,
    pub to: String,
    /// The address, with no method.
    pub path: String,
}

/// A file that puts addresses into an app, when a program of the repository
/// starts this app (33k): the picture shows each one as a way in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WayInFact {
    pub app: StableName,
    pub path: String,
    /// The way in whose app it starts too.
    pub runs: Option<String>,
}

/// What the way of an address leaves out (35a).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WayLimits {
    /// One short text for each thing, the most important first.
    pub left_out: Vec<String>,
    /// The libraries of the App that write queries with no text of SQL. One
    /// empty name: the map cannot follow the requests to the tables, and the
    /// card of an address with no table says so with no library.
    pub builders: Vec<String>,
    /// The sentence for the file with the address; none for the one of a
    /// file of routes. `{}` is its name.
    pub start: Option<String>,
    /// True when a long list of names has the nearest ones first (35c).
    pub nearest: bool,
}
