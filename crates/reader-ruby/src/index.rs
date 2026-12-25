//! The constants of an App (27c, "Constants by the naming rule of
//! Zeitwerk"; D403, D407): the name of each kept file from its root, the
//! full name of each `class` and `module`, the owner of a known name, and
//! the file of a reference by the lexical nesting of Ruby.

use std::collections::{BTreeSet, HashMap};

use crate::paths::{at_or_below, below, in_folder};

/// What the index knows of one name.
#[derive(Clone, Debug, Default)]
struct Known {
    /// The files whose path names it, with the path name in snake case.
    by_path: Vec<(String, String)>,
    /// The files that declare it.
    declared: BTreeSet<String>,
}

/// The known names of an App, by their key: each segment in lowercase
/// with no `_` (D407).
#[derive(Clone, Debug, Default)]
pub(crate) struct Index {
    names: HashMap<String, Known>,
}

/// The key of a segment: lowercase, with no `_`.
fn segment_key(segment: &str) -> String {
    segment
        .chars()
        .filter(|c| *c != '_')
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The key of a full name.
fn key(segments: &[&str]) -> String {
    segments
        .iter()
        .map(|s| segment_key(s))
        .collect::<Vec<_>>()
        .join("::")
}

/// A constant name in snake case, as Rails writes its file:
/// `HTTPClient` gives `http_client`.
pub(crate) fn underscore(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::with_capacity(name.len() + 4);
    for (at, c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() && at > 0 {
            let before = chars[at - 1];
            let after = chars.get(at + 1).copied();
            let lower_before = before.is_ascii_lowercase() || before.is_ascii_digit();
            let acronym_end =
                before.is_ascii_uppercase() && after.is_some_and(|a| a.is_ascii_lowercase());
            if lower_before || acronym_end {
                out.push('_');
            }
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// The roots of an App folder: the folders from which a path names a
/// constant.
pub(crate) fn roots(folder: &str, rails: bool, gem: bool, kept: &[&str]) -> Vec<String> {
    let mut roots = vec![in_folder(folder, "lib")];
    if rails {
        let app = in_folder(folder, "app");
        let mut found = BTreeSet::new();
        for path in kept {
            let rest = below(&app, path);
            if at_or_below(&app, path)
                && let Some((first, _)) = rest.split_once('/')
            {
                found.insert(in_folder(&app, first));
            }
        }
        for root in found {
            roots.push(in_folder(&root, "concerns"));
            roots.push(root);
        }
    } else if !gem {
        roots.push(folder.to_owned());
    }
    roots
}

/// The name of a kept file from the deepest root that holds it, as
/// segments, or `None`.
pub(crate) fn path_name<'a>(roots: &[String], path: &'a str) -> Option<Vec<&'a str>> {
    let root = roots
        .iter()
        .filter(|root| at_or_below(root, path) && root.as_str() != path)
        .max_by_key(|root| {
            if root.as_str() == "." {
                0
            } else {
                root.len() + 1
            }
        })?;
    let rest = below(root, path).strip_suffix(".rb")?;
    Some(rest.split('/').collect())
}

impl Index {
    /// Adds the name of a kept file, and of each namespace folder above
    /// it below its root.
    pub(crate) fn add_path(&mut self, roots: &[String], path: &str) {
        let Some(segments) = path_name(roots, path) else {
            return;
        };
        let snake = segments.join("::");
        self.names
            .entry(key(&segments))
            .or_default()
            .by_path
            .push((snake, path.to_owned()));
        for end in 1..segments.len() {
            self.names.entry(key(&segments[..end])).or_default();
        }
    }

    /// Adds a full name that a kept file declares.
    pub(crate) fn add_declared(&mut self, name: &str, path: &str) {
        let segments: Vec<&str> = name.split("::").collect();
        self.names
            .entry(key(&segments))
            .or_default()
            .declared
            .insert(path.to_owned());
    }

    /// Adds each name of another index: the gems of the repository that
    /// the App names (27c).
    pub(crate) fn extend(&mut self, other: &Index) {
        for (name, known) in &other.names {
            let mine = self.names.entry(name.clone()).or_default();
            mine.by_path.extend(known.by_path.iter().cloned());
            mine.declared.extend(known.declared.iter().cloned());
        }
    }

    /// The owner of a name, by its segments as the code writes them.
    fn owner(&self, segments: &[&str]) -> Option<&str> {
        let known = self.names.get(&key(segments))?;
        match known.by_path.as_slice() {
            [(_, path)] => return Some(path),
            [] => {}
            many => {
                let snake: Vec<String> = segments.iter().map(|s| underscore(s)).collect();
                let snake = snake.join("::");
                let equal: Vec<&(String, String)> =
                    many.iter().filter(|(name, _)| *name == snake).collect();
                return match equal.as_slice() {
                    [(_, path)] => Some(path),
                    _ => None,
                };
            }
        }
        match known.declared.len() {
            1 => known.declared.first().map(String::as_str),
            _ => None,
        }
    }

    /// True when the App itself declares the name or has a file of it: a
    /// gem with that constant is then not used (27c).
    pub(crate) fn knows(&self, name: &str) -> bool {
        let segments: Vec<&str> = name.trim_start_matches("::").split("::").collect();
        self.names.contains_key(&key(&segments))
    }

    /// The file of a full name, tried first inside each name of the
    /// nesting (innermost first) and then at the top, with no shorter
    /// name: `Admin::OrdersController` gives its own file or `None`
    /// (27e, the controller of a route).
    pub(crate) fn exact(&self, name: &str, nesting: &[String]) -> Option<&str> {
        let segments: Vec<&str> = name.trim_start_matches("::").split("::").collect();
        nesting
            .iter()
            .map(|outer| {
                let mut full: Vec<&str> = outer.split("::").collect();
                full.extend_from_slice(&segments);
                full
            })
            .chain(std::iter::once(segments.clone()))
            .find_map(|full| self.owner(&full))
    }

    /// The file of the class above a class. `class Api::Rooms < Rooms` has
    /// `Rooms` above it, not itself.
    pub(crate) fn above(&self, class: &str, superclass: &str) -> Option<&str> {
        let mut nesting = Vec::new();
        let mut outer = class;
        while let Some((up, _)) = outer.rsplit_once("::") {
            if format!("{up}::{superclass}") != class {
                nesting.push(up.to_owned());
            }
            outer = up;
        }
        self.resolve(superclass, &nesting)
    }

    /// The file of a reference in a file, with its nesting (the full
    /// names around it, innermost first), or `None` (27c, "The
    /// resolution").
    pub(crate) fn resolve(&self, reference: &str, nesting: &[String]) -> Option<&str> {
        let (absolute, rest) = match reference.strip_prefix("::") {
            Some(rest) => (true, rest),
            None => (false, reference),
        };
        let segments: Vec<&str> = rest.split("::").collect();
        let first = segments[0];
        let mut candidates: Vec<Vec<&str>> = Vec::new();
        if !absolute {
            for outer in nesting {
                let mut candidate: Vec<&str> = outer.split("::").collect();
                candidate.push(first);
                candidates.push(candidate);
            }
        }
        candidates.push(vec![first]);
        let meaning = candidates
            .into_iter()
            .find(|candidate| self.names.contains_key(&key(candidate)))?;
        let mut full = meaning;
        full.extend_from_slice(&segments[1..]);
        (1..=full.len())
            .rev()
            .find_map(|end| self.owner(&full[..end]))
    }
}

#[cfg(test)]
mod tests;
