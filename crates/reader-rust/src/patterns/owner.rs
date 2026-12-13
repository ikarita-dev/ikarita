//! The owner of an entry point or a page (02b, 04d): the deepest part that
//! contains the code at its place. That is a module written inside a file
//! whose span holds the line, else the module whose file it is, else the
//! crate. The spans of one file nest or do not meet, so one sweep over
//! the sorted lines finds each owner: the work grows with the number of
//! places and parts, times a logarithm.

use std::collections::HashMap;

use ikarita_model::{PartFact, Place};

/// The index of the parts of one crate. The part at index 0 is the crate.
pub(crate) struct Owners {
    /// The module part of each file: the first in byte order of name.
    by_file: HashMap<String, usize>,
    /// The spans of the modules written inside each file, by first line,
    /// then the outer span first.
    spans: HashMap<String, Vec<(u32, u32, usize)>>,
}

impl Owners {
    pub(crate) fn new(parts: &[PartFact]) -> Self {
        let mut by_file: HashMap<String, usize> = HashMap::new();
        let mut spans: HashMap<String, Vec<(u32, u32, usize)>> = HashMap::new();
        for (at, part) in parts.iter().enumerate().skip(1) {
            if let Some(span) = &part.span {
                spans.entry(span.path.clone()).or_default().push((
                    span.first_line,
                    span.last_line,
                    at,
                ));
            }
            for file in &part.own_files {
                by_file
                    .entry(file.clone())
                    .and_modify(|known| {
                        if parts[at].name < parts[*known].name {
                            *known = at;
                        }
                    })
                    .or_insert(at);
            }
        }
        for list in spans.values_mut() {
            list.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
        }
        Owners { by_file, spans }
    }

    /// The index of the owner of each place, in the order of the places.
    pub(crate) fn owners(&self, places: &[Place]) -> Vec<usize> {
        let mut owners: Vec<usize> = places
            .iter()
            .map(|place| self.by_file.get(&place.path).copied().unwrap_or(0))
            .collect();
        let mut by_path: HashMap<&str, Vec<(u32, usize)>> = HashMap::new();
        for (at, place) in places.iter().enumerate() {
            if let Some(line) = place.line {
                by_path.entry(&place.path).or_default().push((line, at));
            }
        }
        for (path, mut lines) in by_path {
            let Some(spans) = self.spans.get(path) else {
                continue;
            };
            lines.sort_unstable();
            let mut open: Vec<(u32, usize)> = Vec::new();
            let mut next = 0;
            for (line, at) in lines {
                while let Some(&(first, last, part)) = spans.get(next) {
                    if first > line {
                        break;
                    }
                    while open.last().is_some_and(|&(end, _)| end < first) {
                        open.pop();
                    }
                    open.push((last, part));
                    next += 1;
                }
                while open.last().is_some_and(|&(end, _)| end < line) {
                    open.pop();
                }
                if let (Some(&(_, part)), Some(owner)) = (open.last(), owners.get_mut(at)) {
                    *owner = part;
                }
            }
        }
        owners
    }
}

#[cfg(test)]
mod tests;
