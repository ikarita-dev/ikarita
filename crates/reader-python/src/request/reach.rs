//! What a request can reach from the function that answers it (33k): the
//! functions, and the tables of the SQL text of each one.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::sql::{self, Schema};
use ikarita_model::{FunctionLines, OpenQuery, Place, StepFact, Stop, TableAccess, TableFact};

use super::code::{Bound, Code, Id, Value};
use super::depends;
use super::outline::{Bind, Ex};
use super::{OPEN_TABLE, RequestFacts, entry};

pub(super) struct Reach<'c, 'r> {
    pub code: &'c Code<'r>,
    pub schema: OnceCell<Schema>,
    pub made: &'c dyn Fn() -> Schema,
}

/// What one function reaches itself.
#[derive(Default)]
struct Own {
    functions: BTreeSet<Id>,
    tables: BTreeSet<(String, TableAccess, Place)>,
    open: BTreeSet<Place>,
    missing: BTreeSet<(String, Place)>,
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
        facts: &mut RequestFacts,
    ) -> (HashSet<Id>, BTreeMap<String, Place>) {
        let mut steps: BTreeSet<StepFact> = BTreeSet::new();
        let mut tables: BTreeSet<TableFact> = BTreeSet::new();
        let mut open: BTreeSet<OpenQuery> = BTreeSet::new();
        let mut missing: BTreeMap<String, Place> = BTreeMap::new();
        let mut seen: HashSet<Id> = HashSet::new();
        let mut front: Vec<(Id, BTreeSet<Id>)> = answers.into_iter().collect();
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
            for to in own.functions.into_iter().filter(|to| *to != id) {
                steps.insert(StepFact {
                    from: from.clone(),
                    to: self.stop(to),
                    sure: true,
                });
                front.push((to, BTreeSet::new()));
            }
            tables.extend(
                own.tables
                    .into_iter()
                    .map(|(table, access, place)| TableFact {
                        from: from.clone(),
                        table,
                        access,
                        sure: true,
                        place,
                    }),
            );
            open.extend(own.open.into_iter().map(|place| OpenQuery {
                from: from.clone(),
                place,
            }));
            for (table, place) in own.missing {
                let first = missing.entry(table).or_insert_with(|| place.clone());
                *first = place.min(first.clone());
            }
        }
        let places: BTreeSet<&Place> = open.iter().map(|own| &own.place).collect();
        let entries = places
            .into_iter()
            .map(|place| entry(OPEN_TABLE, place.clone()));
        facts.entries.extend(entries);
        facts.functions = seen.iter().map(|id| self.lines(*id)).collect();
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
        let mut front: Vec<&'r Ex> = function.runs.iter().collect();
        while let Some(ex) = front.pop() {
            match ex {
                Ex::Text(_, line) => self.sql(ex, id, *line, &mut own),
                Ex::Sum(parts, line) => {
                    self.sql(ex, id, *line, &mut own);
                    let parts = parts.iter();
                    front.extend(parts.filter(|own| !matches!(own, Ex::Text(..) | Ex::Name(_))));
                }
                Ex::Name(_) => self.constant(ex, id, &mut own),
                Ex::Field(on, name) => {
                    self.constant(ex, id, &mut own);
                    if let Some(on) = code.value(on, id, 0)
                        && let Some(class) = code.object(&on, 0)
                        && let Some(Value::Function(to)) = code.of_class(class, name, 0)
                        && code.is_property(to)
                    {
                        own.functions.insert(to);
                    }
                    front.push(on);
                }
                Ex::Call(call) => {
                    self.runs(&call.callee, id, true, 0, &mut own.functions);
                    let named = call.named.iter().map(|own| &own.1);
                    for arg in call.args.iter().chain(named.clone()) {
                        self.runs(arg, id, false, 0, &mut own.functions);
                    }
                    // `"… FROM {}".format(table)` is the text, not its start.
                    if let Ex::Field(on, name) = &call.callee
                        && name == "format"
                        && matches!(**on, Ex::Text(..) | Ex::Sum(..))
                    {
                        self.sql(ex, id, call.line, &mut own);
                        front.extend(call.args.iter().chain(named));
                    } else {
                        front.extend(ex.inner());
                    }
                }
                ex => front.extend(ex.inner()),
            }
        }
        own
    }

    fn method(&self, class: Id, name: &str) -> Option<Id> {
        match self.code.of_class(class, name, 0)? {
            Value::Function(id) => Some(id),
            _ => None,
        }
    }

    /// The functions that a value runs: the one of a call, or one that a call
    /// gives to another function (D1141).
    fn runs(&self, ex: &'r Ex, scope: Id, is_called: bool, depth: usize, own: &mut BTreeSet<Id>) {
        if depth > 6 {
            return;
        }
        let values = match ex {
            Ex::Name(name) => self.code.all_of(name, scope),
            Ex::Field(..) => self.code.value(ex, scope, 0).into_iter().collect(),
            Ex::Either(all) => {
                for ex in all {
                    self.runs(ex, scope, is_called, depth + 1, own);
                }
                return;
            }
            // `HANDLERS[kind](…)`: each item that the code can call.
            Ex::Index(..) if is_called => {
                for (item, at) in self.code.items(ex, scope) {
                    if !matches!(item, Ex::Index(..)) {
                        self.runs(item, at, true, depth + 1, own);
                    }
                }
                return;
            }
            _ => return,
        };
        for value in values {
            match value.clone() {
                Value::Function(id) => {
                    own.insert(id);
                }
                Value::Class(class) if is_called => {
                    let start = ["__init__", "__post_init__"];
                    own.extend(start.iter().filter_map(|name| self.method(class, name)));
                }
                Value::Bound(Bound {
                    value: Some(ex),
                    scope,
                    each,
                    ..
                }) => match ex {
                    Ex::Name(_) | Ex::Field(..) | Ex::Either(_) | Ex::Index(..) if !each => {
                        self.runs(ex, scope, is_called, depth + 1, own);
                    }
                    // `for step in (load, save): step(conn)`.
                    ex if each && is_called => {
                        for (list, at) in self.code.items(ex, scope) {
                            for item in list.inner() {
                                self.runs(item, at, true, depth + 1, own);
                            }
                        }
                    }
                    _ if is_called => own.extend(self.call_of(&value)),
                    _ => {}
                },
                _ if is_called => own.extend(self.call_of(&value)),
                _ => {}
            }
        }
    }

    /// `checker(…)` for an object of a class with `__call__`.
    fn call_of(&self, value: &Value<'r>) -> Option<Id> {
        let class = self.code.object(value, 0)?;
        self.method(class, "__call__")
    }

    /// The functions of each `Depends(…)` in an expression, also through the
    /// name of a type. `of` is the type of the parameter.
    fn depends(&self, ex: &'r Ex, of: Option<&'r Ex>, scope: Id, depth: usize, own: &mut Own) {
        if depth > 6 {
            return;
        }
        match ex {
            Ex::Name(_) | Ex::Field(..) => {
                // `SessionDep = Annotated[Session, Depends(get_db)]`.
                if let Some(Value::Bound(Bound {
                    value: Some(ex),
                    scope,
                    each: false,
                    ..
                })) = self.code.value(ex, scope, 0)
                {
                    self.depends(ex, Some(ex), scope, depth + 1, own);
                }
            }
            Ex::Index(..) | Ex::Either(_) => {
                for ex in ex.inner() {
                    self.depends(ex, of, scope, depth + 1, own);
                }
            }
            ex => {
                for call in depends::all(ex) {
                    self.given(call.at(0, "dependency"), of, scope, own);
                }
            }
        }
    }

    /// The function of one `Depends(…)`.
    pub(super) fn given_by(&self, ex: &'r Ex, scope: Id) -> BTreeSet<Id> {
        let mut own = Own::default();
        self.depends(ex, None, scope, 0, &mut own);
        own.functions
    }

    fn given(&self, ex: Option<&'r Ex>, of: Option<&'r Ex>, scope: Id, own: &mut Own) {
        let Some(ex) = ex else {
            // `Depends()` makes an object of the type of the parameter.
            let of = match of {
                Some(Ex::Index(_, args)) => args.first(),
                of => of,
            };
            if let Some(of) = of {
                self.runs(of, scope, true, 0, &mut own.functions);
            }
            return;
        };
        self.runs(ex, scope, true, 0, &mut own.functions);
        // `Depends(get_repository(Users))`: the function that it gives.
        if let Ex::Call(call) = ex {
            self.runs(&call.callee, scope, true, 0, &mut own.functions);
            for arg in &call.args {
                self.runs(arg, scope, false, 0, &mut own.functions);
            }
            if let Some(value) = self.code.value(ex, scope, 0) {
                own.functions.extend(self.call_of(&value));
            }
        }
    }

    /// The text of a constant of a module or of a class: `db.execute(QUERY)`.
    fn constant(&self, ex: &'r Ex, scope: Id, own: &mut Own) {
        let Some(Value::Bound(Bound {
            value: Some(value),
            scope: at,
            each: false,
            ..
        })) = self.code.value(ex, scope, 0)
        else {
            return;
        };
        // The text of a name of the function is in the function itself.
        if at == scope {
            return;
        }
        let mut front = vec![value];
        while let Some(ex) = front.pop() {
            match ex {
                Ex::Text(_, line) | Ex::Sum(_, line) => self.sql(ex, at, *line, own),
                Ex::List(all) | Ex::Either(all) => front.extend(all),
                _ => {}
            }
        }
    }

    /// The tables of a text, with the place of its code.
    fn sql(&self, ex: &'r Ex, scope: Id, line: u32, own: &mut Own) {
        if let Ex::Text(text, _) = ex
            && !is_sql(text)
        {
            return;
        }
        for text in self.code.texts(ex, scope) {
            if !is_sql(&text) {
                continue;
            }
            let schema = self.schema();
            let tables = sql::tables(&schema.with_ends(&text));
            let place = Place::line(self.code.paths[scope.file], line);
            if !schema.is_empty() {
                let missing = sql::sure_tables(&text).into_iter();
                let missing = missing.filter(|table| schema.table(table).is_none());
                own.missing
                    .extend(missing.map(|table| (table, place.clone())));
            }
            // A name counts only when the repository makes the table.
            for named in &tables.named {
                if let Some(table) = schema.table(&named.table) {
                    own.tables
                        .insert((table.to_owned(), named.access, place.clone()));
                }
            }
            if tables.open && tables.complete {
                own.open.insert(place);
            }
        }
    }
}

/// True for a text that can be SQL, also for a part that has a whole query in
/// it: `EXISTS (SELECT 1 FROM people WHERE …)`.
fn is_sql(text: &str) -> bool {
    sql::is_sql(text)
        || text
            .split_once("SELECT ")
            .is_some_and(|(_, rest)| rest.contains("FROM "))
}
