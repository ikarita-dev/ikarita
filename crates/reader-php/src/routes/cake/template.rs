use std::collections::HashMap;

use ikarita_model::{Budget, Place};

use super::Connected;
use crate::parse::HOLE;

/// One piece of the path of a route.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    Text(String),
    /// `{id}`, or `:id` in a path with no braces before CakePHP 5: the name,
    /// and the key as the code writes it.
    Key(String, String),
}

/// The path of a route, with its keys (`Route::_writeRoute` of CakePHP).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Template {
    pieces: Vec<Piece>,
}

/// The first key of a text: its start, its end and its name.
fn key(text: &str, open: char) -> Option<(usize, usize, &str)> {
    let is_word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
    text.match_indices(open).find_map(|(at, _)| {
        let rest = &text[at + 1..];
        let name = &rest[..rest.find(|c| !is_word(c)).unwrap_or(rest.len())];
        if open == '{' {
            let is_key = name.starts_with(|c: char| c.is_ascii_alphabetic())
                && rest[name.len()..].starts_with('}');
            return is_key.then_some((at, at + name.len() + 2, name));
        }
        let name = name.trim_end_matches(['-', '_']);
        (!name.is_empty()).then_some((at, at + name.len() + 1, name))
    })
}

impl Template {
    /// `colons` is false for CakePHP 5, where `:id` is a fixed text.
    pub(super) fn new(path: &str, colons: bool) -> Self {
        let open = if colons && key(path, '{').is_none() {
            ':'
        } else {
            '{'
        };
        let mut pieces = Vec::new();
        let mut rest = path;
        while let Some((start, end, name)) = key(rest, open) {
            if start > 0 {
                pieces.push(Piece::Text(rest[..start].to_owned()));
            }
            pieces.push(Piece::Key(name.to_owned(), rest[start..end].to_owned()));
            rest = &rest[end..];
        }
        if !rest.is_empty() {
            pieces.push(Piece::Text(rest.to_owned()));
        }
        Template { pieces }
    }

    pub(super) fn has(&self, name: &str) -> bool {
        self.pieces
            .iter()
            .any(|piece| matches!(piece, Piece::Key(key, _) if key == name))
    }

    /// The path with a value for some of its keys.
    pub(super) fn path(&self, value: impl Fn(&str) -> Option<String>) -> String {
        self.pieces
            .iter()
            .map(|piece| match piece {
                Piece::Text(text) => text.clone(),
                Piece::Key(name, written) => value(name).unwrap_or_else(|| written.clone()),
            })
            .collect()
    }

    /// The fixed start of the path (`Route::staticPath`).
    fn start(&self) -> String {
        let text = match self.pieces.first() {
            Some(Piece::Text(text)) => text.as_str(),
            _ => "",
        };
        if self.pieces.len() > 1 {
            return text.to_owned();
        }
        match text.split_once('*') {
            Some((before, _)) => match before.trim_end_matches('/') {
                "" => "/".to_owned(),
                short => short.to_owned(),
            },
            None => text.to_owned(),
        }
    }

    /// The path with one letter that no path has for each key.
    fn shape(&self) -> String {
        self.path(|_| Some(ANY.to_string()))
    }
}

/// A key in a shape.
const ANY: char = '\u{0}';

/// True when a route with the shape `wide` answers each request that the
/// path `narrow` answers.
fn covers(wide: &str, narrow: &str) -> bool {
    let (wide, rest) = match wide.strip_suffix("/**").or(wide.strip_suffix("/*")) {
        Some(short) => (short, true),
        None => (wide, false),
    };
    let ends = |path: &str| path.ends_with("/*") || path.ends_with("/**");
    if !rest && ends(narrow) {
        return false;
    }
    let narrow = narrow.trim_end_matches('*').trim_end_matches('/');
    let mut left = narrow.split('/').skip(1);
    for part in wide.split('/').skip(1).filter(|part| !part.is_empty()) {
        let Some(other) = left.next() else {
            return false;
        };
        let any = part.len() == 1 && part.starts_with(ANY);
        if !any && part != other {
            return false;
        }
    }
    rest || left.next().is_none()
}

/// The routes that answer each request of their path, by their fixed start.
pub(super) struct Order {
    /// The place in the list, and the shape.
    starts: HashMap<String, Vec<(usize, String)>>,
}

impl Order {
    pub(super) fn new(list: &[Connected]) -> Self {
        let mut starts: HashMap<String, Vec<(usize, String)>> = HashMap::new();
        for (at, route) in list.iter().enumerate() {
            let shape = route.template.shape();
            if !route.limits.is_open() || shape.contains(HOLE) {
                continue;
            }
            let start = route.template.start();
            starts.entry(start).or_default().push((at, shape));
        }
        Order { starts }
    }

    /// True when another route answers each request of a path of the route
    /// `at`: CakePHP tries the longest fixed start first, then the order of
    /// the code.
    pub(super) fn hides(
        &self,
        list: &[Connected],
        at: usize,
        path: &str,
        budget: &mut Budget,
    ) -> bool {
        if path.contains(HOLE) {
            return false;
        }
        let route = &list[at];
        let own = route.template.start().len();
        let ends = path.char_indices().map(|(at, c)| at + c.len_utf8());
        for end in ends.filter(|end| *end >= own) {
            let Some(others) = self.starts.get(&path[..end]) else {
                continue;
            };
            for (other, shape) in others {
                if end == own && *other >= at {
                    break;
                }
                if !budget.steps(1) {
                    return false;
                }
                let first = &list[*other];
                if *other != at && first.always_before(route) && covers(shape, path) {
                    return true;
                }
            }
        }
        false
    }
}

/// Where a route is in the code, for the routes that it hides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    pub place: Place,
    /// True for `config/routes.php` of the app: CakePHP loads it first.
    pub main: bool,
    /// The branches around it: it does not always run.
    pub branches: Vec<(u32, u32)>,
    /// True when a branch includes its file.
    pub maybe: bool,
}

impl Spot {
    /// True when this code runs each time that the other code runs.
    pub(super) fn runs_with(&self, other: &Spot) -> bool {
        if self.place.path == other.place.path {
            return self
                .branches
                .iter()
                .all(|branch| other.branches.contains(branch));
        }
        self.main && !self.maybe && self.branches.is_empty()
    }
}
