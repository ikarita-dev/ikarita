//! What a request can reach from the function that answers it (33k): the
//! functions, and the tables of the SQL text of each one.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::sql::Schema;
use ikarita_model::{FunctionLines, OpenQuery, Place, Stop, TableAccess};

use super::code::{Code, Id, Value};
use super::django::{Django, Uses};
use super::orm::Tables;
use super::outline::{Bind, Ex};
use super::{OPEN_TABLE, RequestFacts, entry};

mod found;
mod orm;
mod said;
mod tables;
mod unread;
mod values;

use found::Found;
pub(super) use found::View;

pub(super) struct Reach<'c, 'r> {
    pub code: &'c Code<'r>,
    pub orm: &'c Tables<'r>,
    pub django: &'c Django<'c, 'r>,
    /// The functions that answer an address of Django.
    pub addresses: OnceCell<HashSet<Id>>,
    pub kept: RefCell<orm::Kept>,
    pub schema: OnceCell<Schema>,
    pub made: &'c dyn Fn() -> Schema,
}

/// What one function reaches itself.
#[derive(Default)]
pub(super) struct Own {
    functions: BTreeSet<Id>,
    tables: BTreeSet<(String, TableAccess, Place)>,
    open: BTreeSet<Place>,
    missing: BTreeSet<(String, Place)>,
    relations: BTreeSet<orm::Relation>,
    /// The models of Django whose rows it removes.
    removed: BTreeSet<usize>,
}

/// The methods that `with` runs.
const WITH: [&str; 4] = ["__enter__", "__aenter__", "__exit__", "__aexit__"];

impl<'r> Reach<'_, 'r> {
    pub(super) fn schema(&self) -> &Schema {
        self.schema.get_or_init(self.made)
    }

    pub(super) fn stop(&self, id: Id) -> Stop {
        Stop::member(self.code.paths[id.file], &self.code.function(id).name)
    }

    /// Follows the functions that answer to each one that a request can
    /// reach. `around` are the functions that run before one of them.
    pub(super) fn reach(
        &self,
        answers: BTreeMap<Id, BTreeSet<Id>>,
        views: Vec<(View, Own)>,
        facts: &mut RequestFacts,
    ) -> (HashSet<Id>, BTreeMap<String, Place>) {
        let mut all = Found::default();
        let mut seen: HashSet<Id> = HashSet::new();
        let mut front: Vec<(Id, BTreeSet<Id>)> = answers.into_iter().collect();
        for (at, own) in views {
            facts.functions.push(self.view_lines(&at));
            let next = all.add(self, &self.view_stop(&at), own);
            front.extend(next.into_iter().map(|to| (to, BTreeSet::new())));
        }
        while let Some((id, around)) = front.pop() {
            let is_new = seen.insert(id);
            if !is_new && around.is_empty() {
                continue;
            }
            let from = self.stop(id);
            let mut own = if is_new {
                self.follow(id)
            } else {
                Own::default()
            };
            own.functions.extend(around);
            own.functions.remove(&id);
            let next = all.add(self, &from, own);
            front.extend(next.into_iter().map(|to| (to, BTreeSet::new())));
        }
        let Found {
            mut steps,
            mut tables,
            mut open,
            missing,
            relations,
            removed,
        } = all;
        let relations = self.relations(relations, &mut steps, &mut tables);
        let gone = self.django.gone(removed, &mut steps, &mut tables);
        let unread = self.unread(&seen, &open);
        let query = |(id, line): (Id, u32)| OpenQuery {
            from: self.stop(id),
            place: Place::line(self.code.paths[id.file], line),
        };
        open.extend(unread.unknown.into_iter().map(query));
        let places: BTreeSet<Place> = open.iter().map(|own| own.place.clone()).collect();
        // The first page names their library, and not each of them.
        open.extend(unread.built.into_iter().map(query));
        let entries = places.into_iter().map(|place| entry(OPEN_TABLE, place));
        facts.entries.extend(entries);
        facts
            .functions
            .extend(seen.iter().map(|id| self.lines(*id)));
        facts.functions.extend(relations);
        facts.functions.extend(gone);
        facts.functions.sort();
        facts.steps = steps.into_iter().collect();
        facts.tables = tables.into_iter().collect();
        facts.open_queries = open.into_iter().collect();
        (seen, missing)
    }

    /// `store.claim` for a function at the top of `store.py`: its own name is
    /// often the same in many files.
    fn lines(&self, id: Id) -> FunctionLines {
        let own = self.code.function(id);
        let path = self.code.paths[id.file];
        let mut names = path.trim_end_matches(".py").rsplit('/');
        let file = names.next().filter(|own| *own != "__init__");
        let module = file.or_else(|| names.next()).unwrap_or_default();
        FunctionLines {
            at: self.stop(id),
            name: match own.name.contains('.') || module.is_empty() {
                true => own.name.clone(),
                false => format!("{module}.{}", own.name),
            },
            first: own.line,
            last: own.end,
        }
    }

    /// Adds what a function does with the models of Django.
    fn django(&self, id: Id, own: &mut Own) {
        let models = self.django.models();
        if models.is_empty() {
            return;
        }
        self.of_django(id.file, self.django.follow(id), own);
    }

    fn of_django(&self, file: usize, uses: Uses, own: &mut Own) {
        let models = self.django.models();
        let place = |line: u32| Place::line(self.code.paths[file], line);
        let tables = uses.tables.iter();
        own.tables
            .extend(tables.map(|own| (models.table(own.0).to_owned(), own.1, place(own.2))));
        own.functions.extend(uses.steps.iter().map(|own| own.0));
        own.removed.extend(uses.removed.iter().map(|own| own.0));
        own.open.extend(uses.open.iter().map(|line| place(*line)));
    }

    fn follow(&self, id: Id) -> Own {
        let mut own = Own::default();
        let code = self.code;
        let function = code.function(id);
        let around = Id {
            file: id.file,
            at: function.around,
        };
        for parameter in &function.parameters {
            if let Some(of) = &parameter.of {
                self.depends(of, Some(of), around, 0, &mut own);
            }
            if let Some(value) = &parameter.value {
                self.depends(value, parameter.of.as_ref(), around, 0, &mut own);
            }
        }
        for decorator in &function.decorators {
            self.depends(decorator, None, around, 0, &mut own);
            let name = match decorator {
                Ex::Call(call) => &call.callee,
                name => name,
            };
            if let Some(Value::Function(to)) = code.value(name, around, 0) {
                own.functions.insert(to);
            }
        }
        // `return wrapper`: the caller runs the function that is inside.
        for ex in &function.gives {
            let mut given = BTreeSet::new();
            self.runs(ex, id, false, 0, &mut given);
            let is_inside = |to: &Id| to.file == id.file && code.function(*to).around == id.at;
            own.functions.extend(given.into_iter().filter(is_inside));
        }
        for (_, bind) in &function.binds {
            if let Bind::With(ex) = bind
                && let Some(value) = code.value(ex, id, 0)
                && let Some(class) = code.object(&value, 0)
            {
                own.functions
                    .extend(WITH.iter().filter_map(|name| self.method(class, name)));
            }
        }
        self.orm(id, &mut own);
        self.django(id, &mut own);
        // Each expression with the line of the call or the text around it.
        let waits = self.django.waits(id);
        let runs = function.runs.iter().zip(&function.lines);
        let runs = runs.filter(|(_, line)| !waits.iter().any(|own| own.has(**line)));
        let mut front: Vec<(&'r Ex, u32)> = runs.map(|(ex, _)| (ex, function.line)).collect();
        while let Some((ex, line)) = front.pop() {
            let line = match ex {
                Ex::Text(_, own) | Ex::Sum(_, own) => *own,
                Ex::Call(call) => call.line,
                _ => line,
            };
            let deeper = |all: Vec<&'r Ex>| all.into_iter().map(move |ex| (ex, line));
            match ex {
                Ex::Text(..) => self.sql(ex, id, line, &mut own),
                Ex::Sum(parts, _) => {
                    self.sql(ex, id, line, &mut own);
                    let parts = parts.iter();
                    let parts = parts.filter(|own| !matches!(own, Ex::Text(..) | Ex::Name(_)));
                    front.extend(deeper(parts.collect()));
                }
                Ex::Name(_) => self.constant(ex, id, line, &mut own),
                Ex::Field(on, name) => {
                    self.constant(ex, id, line, &mut own);
                    if let Some(value) = code.value(on, id, 0)
                        && let Some(class) = code.object(&value, 0)
                        && let Some(Value::Function(to)) = code.of_class(class, name, 0)
                        && code.is_property(to)
                        && !self.django.is_other_below(id, on, name)
                    {
                        own.functions.insert(to);
                    }
                    front.push((on, line));
                }
                Ex::Call(call) => {
                    let is_other = matches!(&call.callee, Ex::Field(on, name)
                        if self.django.is_other_below(id, on, name));
                    if !is_other {
                        self.runs(&call.callee, id, true, 0, &mut own.functions);
                    }
                    let named = call.named.iter().map(|own| &own.1);
                    let mut given = BTreeSet::new();
                    for arg in call.args.iter().chain(named.clone()) {
                        self.runs(arg, id, false, 0, &mut given);
                    }
                    // `reverse(add_complete)` names the address of a view, and
                    // does not run it.
                    let addresses = self.addresses.get();
                    given.retain(|to| addresses.is_none_or(|own| !own.contains(to)));
                    own.functions.extend(given);
                    // `"… FROM {}".format(table)` is the text, not its start.
                    if let Ex::Field(on, name) = &call.callee
                        && name == "format"
                        && matches!(**on, Ex::Text(..) | Ex::Sum(..))
                    {
                        self.sql(ex, id, line, &mut own);
                        front.extend(deeper(call.args.iter().chain(named).collect()));
                    } else {
                        front.extend(deeper(ex.inner()));
                    }
                }
                ex => front.extend(deeper(ex.inner())),
            }
        }
        own
    }
}
