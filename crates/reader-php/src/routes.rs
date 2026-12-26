use ikarita_model::{Budget, NotLookedFor, Place};

use crate::entries::{PATH_NOT_FIXED, entry};
use crate::jobs::Task;
use crate::parse::{HOLE, Value};

pub(crate) mod cake;
pub(crate) mod laravel;
pub(crate) mod symfony;

/// The code that answers a route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// The full name of a class, and its method; `None` for a class with one
    /// action.
    Class(String, Option<String>),
    /// Code of the route file, or a template with no controller (D577).
    App,
    /// A component of Livewire, by its name.
    Component(String),
    /// A controller that the text of the code does not name.
    Unknown,
}

/// One route (31e, D576).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Route {
    /// `GET`, or `ANY` for each method.
    pub method: String,
    /// The path as the framework writes it, with `…` for each part that is
    /// not a fixed text (D650).
    pub path: String,
    pub target: Target,
    pub place: Place,
}

/// What the route files of one App give.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Drawn {
    pub routes: Vec<Route>,
    pub entries: Vec<NotLookedFor>,
    /// The names of the views that the route files show themselves, with
    /// the place of the route.
    pub views: Vec<(ViewName, Place)>,
    /// The commands with their code in a route file.
    pub commands: Vec<(String, Place)>,
    pub tasks: Vec<Task>,
    pub budget: Budget,
}

/// The name of a view as the code writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ViewName {
    Blade(String),
    Inertia(String),
    Twig(String),
    /// The path of a template, from the root of the repository.
    File(String),
}

impl Drawn {
    /// Adds a route for each method. A path with a part that is not fixed
    /// also gives its entry.
    fn route(&mut self, methods: &[String], path: &str, target: &Target, place: &Place) {
        if path.contains(HOLE) {
            self.entries
                .push(entry(PATH_NOT_FIXED, Some(place.clone())));
        }
        for method in methods {
            if !self.budget.item(method.len() + path.len() + 1) {
                return;
            }
            self.routes.push(Route {
                method: method.clone(),
                path: path.to_owned(),
                target: target.clone(),
                place: place.clone(),
            });
        }
    }
}

/// The words of HTTP methods in capital letters: `ANY` for none, and `…`
/// when the text of the code does not say them.
fn methods(value: Option<&Value>) -> Vec<String> {
    let mut found: Vec<String> = value
        .map(Value::texts)
        .unwrap_or_default()
        .iter()
        .flat_map(|text| text.split('|'))
        .map(|word| word.trim().to_ascii_uppercase())
        .filter(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_uppercase()))
        .collect();
    found.dedup();
    if found.is_empty() {
        let none = value.is_none_or(|value| *value == Value::List(Vec::new()));
        found.push(if none {
            "ANY".to_owned()
        } else {
            HOLE.to_string()
        });
    }
    found
}

/// A path with one `/` before it.
fn slashed(path: &str) -> String {
    format!("/{}", path.trim().trim_start_matches('/'))
}

/// The parameters with only their names: `{page<\d+>?1}` is `{page?}` and
/// `{post:slug}` is `{post}`.
pub(crate) fn plain_parameters(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..=at]);
        rest = rest[at + 1..].trim_start_matches('!');
        let end = rest.find([':', '<', '?', '}', '/']).unwrap_or(rest.len());
        out.push_str(&rest[..end]);
        rest = &rest[end..];
        if rest.starts_with(':') {
            rest = &rest[rest.find(['<', '?', '}']).unwrap_or(rest.len())..];
        }
        if rest.starts_with('<') {
            // The condition can hold `>` and `}` too.
            let close = rest.find(">}").or_else(|| rest.find(">?"));
            let optional = rest.find(">?").filter(|at| {
                // `>?1}`: a default; `(?<a>?b)` is a part of a condition.
                rest[at + 2..].find('}').is_some() && close.is_none_or(|close| *at < close)
            });
            rest = &rest[optional.or(close).map_or(rest.len(), |at| at + 1)..];
        }
        if rest.starts_with('?') {
            out.push('?');
            rest = &rest[rest.find('}').unwrap_or(rest.len())..];
        }
        if let Some(after) = rest.strip_prefix('}') {
            out.push('}');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::plain_parameters;

    #[test]
    fn a_parameter_keeps_only_its_name() {
        for (written, plain) in [
            ("/a/{id}/b", "/a/{id}/b"),
            ("/a/{id?}", "/a/{id?}"),
            ("/a/{post:slug}", "/a/{post}"),
            ("/a/{page<\\d+>?1}", "/a/{page?}"),
            ("/a/{year<\\d{4}>}/{slug}", "/a/{year}/{slug}"),
            ("/a/{!page<\\d+>}", "/a/{page}"),
            ("/a/{x<a?b>}-{y}.{_format}", "/a/{x}-{y}.{_format}"),
            ("/a/{", "/a/{"),
            ("/a", "/a"),
        ] {
            assert_eq!(plain_parameters(written), plain);
        }
    }
}
