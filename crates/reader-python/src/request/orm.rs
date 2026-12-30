//! The tables that a class of SQLAlchemy or SQLModel makes (33l), with their
//! columns and their relations.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use super::code::{Bound, Code, Id, Value};
use super::outline::{Bind, Call, Class, Ex};

mod columns;
mod relations;
mod rows;
mod uses;

pub(super) use columns::{sql, written};
pub(super) use relations::Relation;
pub(super) use uses::Uses;

/// The libraries whose classes make tables.
const LIBRARIES: [&str; 2] = ["sqlalchemy", "sqlmodel"];

/// The classes and the calls of the libraries that start a family of tables.
const BASES: [&str; 6] = [
    "DeclarativeBase",
    "DeclarativeBaseNoMeta",
    "SQLModel",
    "declarative_base",
    "automap_base",
    "generate_base",
];

/// The most classes above a class.
const DEEPEST: usize = 10;

/// One table.
#[derive(Debug)]
pub(super) struct Table<'r> {
    pub name: String,
    /// None for `Table("movies", metadata, …)`.
    pub class: Option<Id>,
    /// The call that makes a table of Core.
    call: Option<&'r Call>,
    pub file: usize,
    pub line: u32,
    /// The fields of the class and of the ones above it, with their class.
    fields: Vec<(&'r str, &'r Bind, Id)>,
    pub relations: Vec<Relation>,
    /// The tables that a foreign key of this one names.
    pub keys: Vec<String>,
}

impl Table<'_> {
    pub(super) fn has(&self, field: &str) -> bool {
        self.class.is_none() || self.fields.iter().any(|own| own.0 == field)
    }
}

/// The table that an expression names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Named {
    Table(usize),
    /// `cls` in a class that is no table: the class of the call says it.
    Own,
}

/// The rows that are known: an expression, its function, and the place in
/// a row.
type Rows = HashMap<(*const Ex, Id, usize), Option<Named>>;

/// Each table of the code.
#[derive(Debug, Default)]
pub(super) struct Tables<'r> {
    pub all: Vec<Table<'r>>,
    by_class: HashMap<Id, usize>,
    /// By the place of its call in the memory.
    by_call: HashMap<*const Call, usize>,
    rows: RefCell<Rows>,
    /// The classes that make a table whose name the code does not say.
    pub unnamed: Vec<Id>,
}

/// The full name of a thing of the two libraries that an expression names,
/// also through a name of the code: `insert = pg_insert if … else insert`.
pub(super) fn library<'r>(code: &Code<'r>, ex: &'r Ex, scope: Id, depth: usize) -> Option<String> {
    let is_own = |full: &str| {
        let first = full.split('.').next().unwrap_or_default();
        LIBRARIES.contains(&first)
    };
    match code.value(ex, scope, 0)? {
        Value::Lib(full) | Value::Made(full, ..) if is_own(&full) => Some(full),
        Value::Bound(Bound {
            value: Some(own),
            scope,
            each: false,
            ..
        }) if depth < 4 => match own {
            Ex::Either(all) => all
                .iter()
                .find_map(|own| library(code, own, scope, depth + 1)),
            own => library(code, own, scope, depth + 1),
        },
        _ => None,
    }
}

/// The last name of `sqlalchemy.orm.relationship`.
fn end(full: &str) -> &str {
    full.rsplit('.').next().unwrap_or_default()
}

/// The function around a class.
fn around(code: &Code<'_>, class: Id) -> Id {
    Id {
        file: class.file,
        at: code.class(class).around,
    }
}

/// The classes directly above a class.
fn above(code: &Code<'_>, class: Id) -> Vec<Id> {
    let scope = around(code, class);
    let bases = code.class(class).bases.iter();
    bases
        .filter_map(|base| class_of(code, base, scope, 0))
        .collect()
}

fn class_of<'r>(code: &Code<'r>, ex: &'r Ex, scope: Id, depth: usize) -> Option<Id> {
    match code.value(ex, scope, 0)? {
        Value::Class(id) => Some(id),
        // `def make_base(): class Base(DeclarativeBase): … return Base`.
        Value::Result(id) => {
            let given = code.function(id).gives.first()?;
            (depth < 4).then(|| class_of(code, given, id, depth + 1))?
        }
        Value::Bound(Bound {
            value: Some(own),
            scope,
            each: false,
            ..
        }) if depth < 4 => class_of(code, own, scope, depth + 1),
        _ => None,
    }
}

/// The class, then each one above it.
fn line_of(code: &Code<'_>, class: Id) -> Vec<Id> {
    let mut found = vec![class];
    let mut at = 0;
    while at < found.len() && found.len() < DEEPEST * 4 {
        for own in above(code, found[at]) {
            if !found.contains(&own) {
                found.push(own);
            }
        }
        at += 1;
    }
    found
}

/// The base of the library that a class starts from.
fn base_of(code: &Code<'_>, line: &[Id]) -> Option<String> {
    line.iter().find_map(|class| {
        let scope = around(code, *class);
        let bases = code.class(*class).bases.iter();
        let mut names = bases.filter_map(|base| library(code, base, scope, 0));
        names.find(|full| BASES.contains(&end(full)))
    })
}

fn text_of<'r>(value: Option<&'r Bind>, code: &Code<'r>, scope: Id) -> Option<String> {
    let Some(Bind::Value(Some(ex), _)) = value else {
        return None;
    };
    match ex {
        Ex::Text(text, _) => Some(text.clone()),
        Ex::Name(_) | Ex::Field(..) => match code.value(ex, scope, 0)? {
            Value::Bound(Bound {
                value: Some(Ex::Text(text, _)),
                each: false,
                ..
            }) => Some(text.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn field<'r>(class: &'r Class, name: &str) -> Option<&'r Bind> {
    let mut fields = class.fields.iter().rev();
    fields.find(|own| own.0 == name).map(|own| &own.1)
}

/// What the code says of the name of a table.
enum Name {
    Known(String),
    /// The code makes it when it runs.
    Unknown,
    /// The class is no table.
    None,
}

/// True for `return cls.__name__.lower()`, also in `str(…)`.
fn gives_small_name(ex: &Ex) -> bool {
    let Ex::Call(call) = ex else {
        return false;
    };
    let Ex::Field(on, name) = &call.callee else {
        return false;
    };
    let on = match &**on {
        Ex::Call(own) if own.callee.last() == "str" => own.args.first(),
        on => Some(on),
    };
    name == "lower" && call.args.is_empty() && on.is_some_and(|on| on.last() == "__name__")
}

fn name_of(code: &Code<'_>, line: &[Id], is_sqlmodel: bool) -> Name {
    let first = code.class(line[0]);
    let own = first.name.rsplit('.').next().unwrap_or_default();
    if field(first, "__abstract__").is_some() || (is_sqlmodel && !first.is_table) {
        return Name::None;
    }
    for class in line {
        match field(code.class(*class), "__tablename__") {
            None => {}
            Some(Bind::Function(at)) => {
                // The base itself has the function and is no table.
                if *class == line[0] {
                    return Name::None;
                }
                let gives = &code
                    .function(Id {
                        file: class.file,
                        at: *at,
                    })
                    .gives;
                return match gives.as_slice() {
                    [ex] if gives_small_name(ex) => Name::Known(own.to_lowercase()),
                    _ => Name::Unknown,
                };
            }
            bind => {
                return text_of(bind, code, around(code, *class))
                    .map_or(Name::Unknown, Name::Known);
            }
        }
    }
    match is_sqlmodel {
        true => Name::Known(own.to_lowercase()),
        false => Name::None,
    }
}

impl<'r> Tables<'r> {
    pub(super) fn new(code: &Code<'r>) -> Self {
        let mut found = Tables::default();
        for (file, outline) in code.outlines.iter().enumerate() {
            for (at, own) in outline.classes.iter().enumerate() {
                if own.bases.is_empty() {
                    continue;
                }
                let class = Id { file, at };
                let line = line_of(code, class);
                let Some(base) = base_of(code, &line) else {
                    continue;
                };
                let name = match name_of(code, &line, end(&base) == "SQLModel") {
                    Name::None => continue,
                    Name::Unknown => {
                        found.unnamed.push(class);
                        continue;
                    }
                    Name::Known(name) => name,
                };
                let mut fields: BTreeMap<usize, Vec<_>> = BTreeMap::new();
                for (place, class) in line.iter().enumerate() {
                    let own = code.class(*class).fields.iter();
                    let own = own.map(|(name, bind)| (name.as_str(), bind, *class));
                    fields.insert(line.len() - place, own.collect());
                }
                found.by_class.insert(class, found.all.len());
                found.all.push(Table {
                    name,
                    class: Some(class),
                    call: None,
                    file,
                    line: own.line,
                    fields: fields.into_values().flatten().collect(),
                    relations: Vec::new(),
                    keys: Vec::new(),
                });
            }
            for (at, own) in outline.functions.iter().enumerate() {
                for (_, bind) in &own.binds {
                    if let Bind::Value(Some(Ex::Call(call)), _) = bind {
                        found.core(code, Id { file, at }, call);
                    }
                }
            }
        }
        found.join(code);
        found
    }

    /// `movies = Table("movies", metadata, Column(…))`.
    fn core(&mut self, code: &Code<'r>, scope: Id, call: &'r Call) {
        let is_table = call.callee.last() == "Table"
            && library(code, &call.callee, scope, 0).is_some_and(|own| end(&own) == "Table");
        let Some(Ex::Text(name, _)) = call.args.first().filter(|_| is_table) else {
            return;
        };
        self.by_call
            .insert(std::ptr::from_ref(call), self.all.len());
        self.all.push(Table {
            name: name.clone(),
            class: None,
            call: Some(call),
            file: scope.file,
            line: call.line,
            fields: Vec::new(),
            relations: Vec::new(),
            keys: Vec::new(),
        });
    }

    pub(super) fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub(super) fn of_class(&self, class: Id) -> Option<usize> {
        self.by_class.get(&class).copied()
    }
}
