//! The models of Django (33m, D1154): which class is a table, its name, and
//! the relations between them.

use std::collections::{BTreeMap, HashMap};

use super::super::code::{Bound, Code, Id, Value};
use super::super::outline::{Bind, Call, Ex};
use super::super::schema::Made;
use super::classes::{Classes, around};

mod bases;
mod joins;
mod names;

use bases::{OUTSIDE, is_model, is_soft};
use names::{label_of, labels, meta};

/// What a relation joins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum How {
    /// The key is in this row.
    Key,
    /// One row on the two sides: `OneToOneField`.
    One,
    /// Many rows on the two sides, with a table between them.
    Both,
    /// The rows that point to any table: `GenericRelation`.
    Generic,
}

/// What the name of a relation gives in a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Joined {
    pub to: usize,
    pub is_many: bool,
    /// The rows are tags: a new word makes one.
    pub is_tags: bool,
    /// The key is in this row, or in the table between the two: a query
    /// compares it without the other table.
    pub is_key: bool,
    pub between: Option<usize>,
}

/// A field with a relation.
#[derive(Clone, Debug)]
pub(super) struct Relation<'r> {
    pub name: &'r str,
    pub how: How,
    pub to: usize,
    pub between: Option<usize>,
    /// The class that writes the field, and the line.
    pub class: Id,
    pub line: u32,
    /// `CASCADE`, `SET_NULL`.
    pub on_delete: String,
    /// `related_name` and `related_query_name`.
    related: Option<String>,
    asked: Option<String>,
    /// The tags of the package `taggit`.
    is_tags: bool,
}

/// The other side of a relation: the model that has the field, and its place
/// in the relations of this model.
pub(super) type Back = (usize, usize);

/// One model.
#[derive(Debug, Default)]
pub(super) struct Model<'r> {
    pub table: String,
    /// None for a table between two models, and for a model of a package.
    pub class: Option<Id>,
    pub file: usize,
    pub line: u32,
    name: String,
    label: String,
    is_proxy: bool,
    /// True when `delete` only marks the row: nothing else goes with it.
    pub is_soft: bool,
    /// True for a table that a package makes.
    is_outside: bool,
    /// The models above it: each one has a table of its own, except for a proxy.
    pub parents: Vec<usize>,
    pub relations: Vec<Relation<'r>>,
    /// By the name of the field in a row, and by the one in a query.
    pub back: BTreeMap<String, Back>,
    asked: BTreeMap<String, Back>,
    /// Each relation to this one, also one with no name on this side.
    pub pointed: Vec<Back>,
    /// The classes of its managers and of their querysets.
    pub managers: Vec<Id>,
    /// The names of its managers.
    pub starts: Vec<&'r str>,
    /// The columns, in the order of the class.
    pub columns: Vec<Column>,
}

/// One column.
#[derive(Clone, Debug)]
pub(super) struct Column {
    pub name: String,
    pub kind: String,
    pub is_first: bool,
    /// The model that the key names.
    pub to: Option<usize>,
}

/// Each model of the code.
#[derive(Debug, Default)]
pub(in crate::request) struct Models<'r> {
    pub(super) all: Vec<Model<'r>>,
    pub(super) by_class: HashMap<Id, usize>,
    /// The number of models that are classes of the repository.
    pub(super) own: usize,
    pub(super) user: usize,
    by_name: HashMap<String, Vec<usize>>,
}

/// The last name of `Outer.Inner`.
fn last(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or_default()
}

pub(super) fn text_of<'r>(code: &Code<'r>, ex: &'r Ex, scope: Id) -> Option<&'r str> {
    match ex {
        Ex::Text(text, _) => Some(text),
        Ex::Name(_) | Ex::Field(..) => match code.value(ex, scope, 0)? {
            Value::Bound(Bound {
                value: Some(Ex::Text(text, _)),
                each: false,
                ..
            }) => Some(text),
            _ => None,
        },
        _ => None,
    }
}

impl<'r> Models<'r> {
    pub(super) fn new(code: &Code<'r>, classes: &Classes) -> Self {
        let mut found = Models::default();
        let labels = labels(code, classes);
        for (file, outline) in code.outlines.iter().enumerate() {
            for (at, own) in outline.classes.iter().enumerate() {
                let class = Id { file, at };
                if own.bases.is_empty() || !is_model(code, classes, class) {
                    continue;
                }
                let meta = meta(code, class);
                // `abstract` does not go down to the next class.
                let has = |name: &str| {
                    let mut fields = meta.iter().flat_map(|id| &code.class(*id).fields);
                    fields.any(|own| own.0 == name)
                };
                if has("abstract") {
                    continue;
                }
                let text = |name: &str| match classes.field(code, meta?, name)? {
                    (Bind::Value(Some(ex), _), own) => text_of(code, ex, around(code, own)),
                    _ => None,
                };
                let name = last(&own.name).to_owned();
                let label = text("app_label").map(str::to_owned);
                let label = label.unwrap_or_else(|| label_of(&labels, code.paths[file]));
                let small = name.to_lowercase();
                let table = match text("db_table") {
                    Some(own) => own.replace('"', ""),
                    None if label.is_empty() => small,
                    None => format!("{label}_{small}"),
                };
                let number = found.all.len();
                found.by_class.insert(class, number);
                found.by_name.entry(name.clone()).or_default().push(number);
                found.all.push(Model {
                    table,
                    class: Some(class),
                    file,
                    line: own.line,
                    name,
                    label,
                    is_proxy: has("proxy"),
                    is_soft: is_soft(code, classes, class),
                    ..Model::default()
                });
            }
        }
        found.own = found.all.len();
        if found.own == 0 {
            return found;
        }
        for (full, table) in OUTSIDE {
            let mut names = full.split('.').rev();
            found.all.push(Model {
                table: table.to_owned(),
                name: names.next().unwrap_or_default().to_owned(),
                label: names.nth(1).unwrap_or_default().to_owned(),
                ..Model::default()
            });
        }
        found.user = found.user_of(code);
        found.join(code, classes);
        found
    }

    /// The model whose table a proxy has.
    pub(super) fn base(&self, at: usize) -> usize {
        let own = &self.all[at];
        let base = own.parents.first().filter(|_| own.is_proxy);
        base.copied().unwrap_or(at)
    }

    /// The model itself, then each one above it.
    pub(super) fn line(&self, at: usize) -> impl Iterator<Item = usize> {
        [at].into_iter().chain(self.all[at].parents.iter().copied())
    }

    /// The tables of one row.
    pub(super) fn tables(&self, at: usize) -> impl Iterator<Item = &str> {
        self.line(at).map(|own| self.all[own].table.as_str())
    }

    pub(in crate::request) fn table(&self, at: usize) -> &str {
        &self.all[at].table
    }

    /// The tables that the classes of the repository make.
    pub(in crate::request) fn made(&self) -> impl Iterator<Item = Made<'_>> {
        let is_outside = |at: usize| (self.own..self.own + OUTSIDE.len()).contains(&at);
        let all = self.all.iter().enumerate();
        let all = all.filter(move |(at, own)| !is_outside(*at) && !own.is_proxy && !own.is_outside);
        all.map(|(at, own)| Made {
            name: &own.table,
            class: own.class,
            at: (own.file, own.line),
            sql: self.sql(at),
        })
    }

    /// True for a table that only a `ManyToManyField` makes.
    pub(super) fn is_between(&self, at: usize) -> bool {
        at >= self.own + OUTSIDE.len()
    }

    pub(in crate::request) fn is_empty(&self) -> bool {
        self.own == 0
    }

    /// What a relation of a row gives; `is_query` for a name in a query.
    pub(super) fn relation(&self, at: usize, name: &str, is_query: bool) -> Option<Joined> {
        self.line(at).find_map(|own| {
            let model = &self.all[own];
            if let Some(own) = model.relations.iter().find(|own| own.name == name) {
                return Some(Joined {
                    to: own.to,
                    is_many: matches!(own.how, How::Both | How::Generic),
                    is_key: own.how != How::Generic,
                    between: own.between,
                    is_tags: own.is_tags,
                });
            }
            let asked = model.asked.get(name).filter(|_| is_query);
            let (to, place) = *asked.or_else(|| model.back.get(name))?;
            let own = &self.all[to].relations[place];
            Some(Joined {
                to,
                is_many: own.how != How::One,
                is_key: own.how == How::Both,
                between: own.between,
                is_tags: false,
            })
        })
    }

    /// True for a row that a table between two models can join.
    pub(super) fn joins(&self, at: usize) -> bool {
        let mut all = self.line(at).flat_map(|own| &self.all[own].relations);
        all.any(|own| own.how == How::Both)
    }

    /// The names of the relations that the class of a model writes.
    pub(super) fn relations(&self, at: usize) -> impl Iterator<Item = &'r str> {
        let all = self.line(at).flat_map(|own| &self.all[own].relations);
        all.map(|own| own.name)
    }

    /// The name of a model for a person: the one of its class.
    pub(super) fn name(&self, at: usize) -> &str {
        &self.all[at].name
    }
}

/// The call of a field: `models.ForeignKey(…)`.
fn call_of(bind: &Bind) -> Option<&Call> {
    match bind {
        Bind::Value(Some(Ex::Call(call)), _) => Some(call),
        _ => None,
    }
}
