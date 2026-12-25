//! The routes of a list: `for _, r := range routes { mux.Handle(r.path,
//! r.handler) }` gives one route for each row of the list.

use super::Routers;
use crate::request::index::Ty;
use crate::request::outline::{At, Step, TypeKind};
use crate::request::texts::is_fixed;
use crate::request::values::Value;
use crate::request::words::Routes;

/// The most rows of one list of routes.
const ROWS: usize = 2_000;

/// What the call of a route says.
#[derive(Default)]
pub(super) struct Told {
    pub path: Option<At>,
    /// The method, as an argument.
    pub word: Option<At>,
    /// The methods of `Methods(…)`.
    pub words: Vec<At>,
    pub fixed: Option<&'static str>,
    /// True for a route that answers each path below its own one.
    pub below: bool,
}

/// The places of the texts and of the handler of one route.
#[derive(Clone)]
pub(super) struct Row {
    path: Option<(usize, At)>,
    words: Vec<(usize, At)>,
    pub handler: Option<(usize, At)>,
}

impl Routers<'_, '_, '_> {
    /// The rows of a route: one, or one for each element of its list.
    pub(super) fn rows(&self, function: usize, told: &Told, handler: Option<At>) -> Vec<Row> {
        let here = |at: At| (function, at);
        let one = Row {
            path: told.path.map(here),
            words: told
                .word
                .iter()
                .chain(&told.words)
                .copied()
                .map(here)
                .collect(),
            handler: handler.map(here),
        };
        let list = told
            .path
            .and_then(|path| self.element(function, path))
            .map(|(element, list)| (element, self.list(function, list, 0)));
        let Some((element, list)) = list.filter(|own| !own.1.is_empty()) else {
            return vec![one];
        };
        let of = |own: &(usize, At), row: (usize, At)| match self.element(function, own.1) {
            Some((other, _)) if other == element => {
                let name = match self.values.index.step(function, own.1) {
                    Some(Step::Select(_, name)) => name.as_str(),
                    _ => return None,
                };
                self.cell(row, name)
            }
            _ => Some(*own),
        };
        let rows = list.into_iter().take(ROWS).map(|row| Row {
            path: one.path.as_ref().and_then(|own| of(own, row)),
            words: one.words.iter().filter_map(|own| of(own, row)).collect(),
            handler: one.handler.as_ref().and_then(|own| of(own, row)),
        });
        rows.collect()
    }

    /// The element of a list that `x.field` reads, and the list.
    fn element(&self, function: usize, at: At) -> Option<(At, At)> {
        let Some(Step::Select(on, _)) = self.values.index.step(function, at) else {
            return None;
        };
        let mut on = *on;
        for _ in 0..8 {
            match self.values.index.step(function, on)? {
                Step::Variable(own) => on = *own.first()?,
                Step::Element(list, _) => return Some((on, *list)),
                _ => return None,
            }
        }
        None
    }

    /// The elements that the code writes in a list.
    fn list(&self, function: usize, at: At, depth: usize) -> Vec<(usize, At)> {
        if depth > 8 {
            return Vec::new();
        }
        let index = self.values.index;
        match index.step(function, at) {
            Some(Step::Make(_, own)) => {
                let made = own.iter().map(|own| (function, own.1));
                made.filter(|own| matches!(index.step(own.0, own.1), Some(Step::Make(..))))
                    .collect()
            }
            Some(Step::Variable(own)) => {
                let own = own.iter();
                own.flat_map(|own| self.list(function, *own, depth + 1))
                    .collect()
            }
            Some(Step::Call(call)) => match self.values.value(function, call.callee) {
                Value::Function(own) => {
                    let gives = index.functions[own].item.gives.iter();
                    gives
                        .flat_map(|at| self.list(own, *at, depth + 1))
                        .collect()
                }
                _ => Vec::new(),
            },
            Some(_) => match self.values.global(function, at) {
                Some((function, at)) => self.list(function, at, depth + 1),
                None => Vec::new(),
            },
            None => Vec::new(),
        }
    }

    /// The value of a field of one element.
    fn cell(&self, (function, at): (usize, At), name: &str) -> Option<(usize, At)> {
        let index = self.values.index;
        let Some(Step::Make(_, own)) = index.step(function, at) else {
            return None;
        };
        if let Some((_, value)) = own.iter().find(|own| own.0 == name) {
            return Some((function, *value));
        }
        // `{"GET", "/books", list}`: the order of the fields of the type.
        let Some(Ty::Own(ty)) = self.values.ty(function, at) else {
            return None;
        };
        let TypeKind::Struct(fields) = &index.types[ty].item.kind else {
            return None;
        };
        let place = fields.iter().position(|field| field.0 == name)?;
        let own = own.get(place).filter(|own| own.0.is_empty())?;
        Some((function, own.1))
    }

    /// The methods and the path of a route; `None` when the path is not a
    /// fixed text at all, or is no path.
    pub(super) fn told(
        &self,
        row: &Row,
        told: &Told,
        routes: Routes,
    ) -> Option<(Vec<String>, String)> {
        let (function, at) = row.path?;
        let mut path = self.values.text(function, at);
        let mut words = Vec::new();
        for (function, at) in &row.words {
            let word = self.word(*function, *at);
            words.extend(word);
        }
        if let Some(word) = told.fixed {
            words.push(word.to_owned());
        }
        // Only the text of the code can be a method that is not known.
        if words.is_empty() && !row.words.is_empty() {
            return None;
        }
        if matches!(routes, Routes::Http | Routes::Chi)
            && let Some((word, rest)) = path.clone().split_once([' ', '\t'])
        {
            rest.trim_start_matches([' ', '\t']).clone_into(&mut path);
            // `"\t/books"` has no method.
            words = vec![if routes == Routes::Http {
                // `net/http` compares the method as it is written.
                word.to_owned()
            } else {
                word.to_uppercase()
            }];
            words.retain(|word| !word.is_empty());
        }
        if words.is_empty() {
            words.push("ANY".to_owned());
        }
        let nothing = path.chars().all(|c| matches!(c, ikarita_model::HOLE | '/'));
        let is_path = match routes {
            Routes::Http => path.contains('/'),
            Routes::Chi => path.starts_with(['/', ikarita_model::HOLE]),
            _ => true,
        };
        ((is_fixed(&path) || !nothing) && is_path).then_some((words, path))
    }

    /// The method names of an argument: a text, or a list of texts.
    fn word(&self, function: usize, at: At) -> Vec<String> {
        if let Some(Step::Make(_, own)) = self.values.index.step(function, at) {
            let own = own.iter().flat_map(|own| self.word(function, own.1));
            return own.collect();
        }
        let text = self.values.text(function, at);
        let fixed = is_fixed(&text) && !text.is_empty();
        fixed.then(|| text.to_uppercase()).into_iter().collect()
    }
}
