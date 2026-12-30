//! What all the functions of the requests reach, and the views of Django that
//! are classes (33m): each one has a stop for each method or action.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FunctionLines, OpenQuery, Place, StepFact, Stop, TableFact};

use super::{Own, Reach, orm};
use crate::request::code::Id;

#[derive(Default)]
pub(super) struct Found {
    pub steps: BTreeSet<StepFact>,
    pub tables: BTreeSet<TableFact>,
    pub open: BTreeSet<OpenQuery>,
    pub missing: BTreeMap<String, Place>,
    pub relations: BTreeMap<orm::Relation, BTreeSet<Stop>>,
    pub removed: BTreeMap<usize, BTreeSet<Stop>>,
}

impl Found {
    /// Adds what one stop reaches itself, and gives the next functions.
    pub(super) fn add(&mut self, reach: &Reach<'_, '_>, from: &Stop, own: Own) -> BTreeSet<Id> {
        let steps = own.functions.iter().map(|to| StepFact {
            from: from.clone(),
            to: reach.stop(*to),
            sure: true,
        });
        self.steps.extend(steps);
        let tables = own.tables.into_iter();
        self.tables
            .extend(tables.map(|(table, access, place)| TableFact {
                from: from.clone(),
                table,
                access,
                sure: true,
                place,
            }));
        self.open
            .extend(own.open.into_iter().map(|place| OpenQuery {
                from: from.clone(),
                place,
            }));
        for relation in own.relations {
            let all = self.relations.entry(relation).or_default();
            all.insert(from.clone());
        }
        for model in own.removed {
            self.removed.entry(model).or_default().insert(from.clone());
        }
        for (table, place) in own.missing {
            let first = self.missing.entry(table).or_insert_with(|| place.clone());
            *first = place.min(first.clone());
        }
        own.functions
    }
}

impl Own {
    /// True for a view with no code of the app and no table.
    pub(in crate::request) fn is_empty(&self) -> bool {
        self.functions.is_empty() && self.tables.is_empty() && self.open.is_empty()
    }
}

/// A view that is a class, with the method of the request or the action; or a
/// function that asks which one of its methods the request has.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::request) struct View {
    pub class: Id,
    pub is_function: bool,
    /// `post`, `list`.
    pub does: String,
    /// `POST`.
    pub verb: String,
    /// `POST`, `list`.
    pub label: String,
}

impl Reach<'_, '_> {
    pub(in crate::request) fn view(&self, at: &View) -> Own {
        let mut own = Own::default();
        if !self.django.models().is_empty() {
            let uses = match at.is_function {
                true => self.django.answer(at.class, &at.verb),
                false => self.django.view(at.class, &at.does, &at.verb),
            };
            self.of_django(at.class.file, uses, &mut own);
        }
        own
    }

    /// The only function of a view for which Django does nothing itself.
    pub(in crate::request) fn alone(&self, at: &View, own: &Own) -> Option<Id> {
        let is_alone = !at.is_function
            && own.functions.len() == 1
            && own.tables.is_empty()
            && own.open.is_empty()
            && own.removed.is_empty();
        let first = own.functions.first().copied().filter(|_| is_alone);
        first.filter(|to| self.django.has(at.class, *to))
    }

    /// The name and the line of the class or of the function.
    fn of_view(&self, at: &View) -> (&str, u32) {
        if at.is_function {
            let own = self.code.function(at.class);
            return (&own.name, own.line);
        }
        let own = self.code.class(at.class);
        (&own.name, own.line)
    }

    pub(in crate::request) fn view_stop(&self, at: &View) -> Stop {
        let (name, _) = self.of_view(at);
        let path = self.code.paths[at.class.file];
        Stop::member(path, &format!("{name} on {}", at.label))
    }

    pub(super) fn view_lines(&self, at: &View) -> FunctionLines {
        let (name, line) = self.of_view(at);
        FunctionLines {
            at: self.view_stop(at),
            name: format!("{name} on {}", at.label),
            first: line,
            last: line,
        }
    }
}
