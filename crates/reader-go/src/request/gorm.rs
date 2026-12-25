//! The tables of GORM (33e, "The tables"): the model of a call, and the
//! name of its table.

use std::collections::HashSet;

use ikarita_model::TableAccess;

use super::index::Ty;
use super::outline::{At, Call, Step, TypeKind};
use super::texts::is_fixed;
use super::values::{Value, Values};
use super::words::is_gorm;

mod names;

pub(super) use names::{table_name, tables};

/// The methods that read rows, and the ones that write them.
const READS: [&str; 12] = [
    "Find",
    "First",
    "Last",
    "Take",
    "Scan",
    "Count",
    "Pluck",
    "Rows",
    "Row",
    "FindInBatches",
    "FirstOrInit",
    "FirstOrCreate",
];
const WRITES: [&str; 9] = [
    "Create",
    "CreateInBatches",
    "Save",
    "Update",
    "Updates",
    "UpdateColumn",
    "UpdateColumns",
    "Delete",
    "FirstOrCreate",
];

/// The methods whose argument is no row of the table.
const NO_ROW: [&str; 7] = [
    "Count",
    "Pluck",
    "Rows",
    "Row",
    "Update",
    "UpdateColumn",
    "UpdateColumns",
];

/// The longest chain of calls on one statement.
const CHAIN: usize = 200;

/// A use of a table by a call of GORM.
pub(super) struct Used {
    pub table: String,
    pub access: TableAccess,
    /// True when `AutoMigrate` or `TableName` makes the model a table.
    pub proven: bool,
}

/// What a call of GORM uses.
pub(super) enum Gorm {
    None,
    Used(Vec<Used>),
    /// A call that reads or writes a table that the reader does not find.
    Open,
}

/// What the calls before a call say.
#[derive(Default)]
struct Before {
    model: Option<usize>,
    table: Option<String>,
    /// An SQL text, which has its tables itself.
    raw: bool,
    loads: Vec<String>,
}

/// The types that `AutoMigrate` makes a table.
pub(super) fn migrated(values: &Values<'_, '_>) -> HashSet<usize> {
    let mut found = HashSet::new();
    for (function, source) in values.index.functions.iter().enumerate() {
        for step in &source.item.steps {
            let Step::Call(call) = step else { continue };
            let Some(Step::Select(_, name)) = values.index.step(function, call.callee) else {
                continue;
            };
            if matches!(name.as_str(), "AutoMigrate" | "CreateTable")
                && is_call(&values.value(function, call.callee))
            {
                for arg in call.args.iter().flatten() {
                    models(values, function, *arg, &mut HashSet::new(), &mut found);
                }
            }
        }
    }
    found
}

fn is_call(value: &Value) -> bool {
    matches!(value, Value::LibMethod(Ty::Lib(path, _), _) if is_gorm(path))
}

/// The types of the values of an argument, also of a list.
fn models(
    values: &Values<'_, '_>,
    function: usize,
    at: At,
    seen: &mut HashSet<(usize, At)>,
    found: &mut HashSet<usize>,
) {
    if !seen.insert((function, at)) {
        return;
    }
    if let Some(ty) = values.ty(function, at).and_then(|ty| row(values, ty)) {
        found.insert(ty);
        return;
    }
    match values.index.step(function, at) {
        Some(Step::Make(_, own)) => {
            for (_, own) in own {
                models(values, function, *own, seen, found);
            }
        }
        Some(Step::Variable(own)) => {
            for own in own {
                models(values, function, *own, seen, found);
            }
        }
        Some(Step::Element(list, _)) => models(values, function, *list, seen, found),
        Some(Step::Call(call)) => {
            if let Value::Function(own) = values.value(function, call.callee) {
                for at in &values.index.functions[own].item.gives {
                    models(values, own, *at, seen, found);
                }
            }
        }
        Some(_) => {
            if let Some((function, at)) = values.global(function, at) {
                models(values, function, at, seen, found);
            }
        }
        None => {}
    }
}

/// The type of one row: a struct of the repository.
fn row(values: &Values<'_, '_>, mut ty: Ty) -> Option<usize> {
    for _ in 0..4 {
        match &ty {
            Ty::Own(own) if is_struct(values, *own) => return Some(*own),
            _ => ty = values.index.element(&ty)?,
        }
    }
    None
}

fn is_struct(values: &Values<'_, '_>, ty: usize) -> bool {
    matches!(values.index.types[ty].item.kind, TypeKind::Struct(_))
}

/// The tables that a call of GORM uses.
pub(super) fn used(
    values: &Values<'_, '_>,
    migrated: &HashSet<usize>,
    function: usize,
    call: &Call,
) -> Gorm {
    let Value::LibMethod(Ty::Lib(path, _), name) = values.value(function, call.callee) else {
        return Gorm::None;
    };
    let name = &*name;
    let (reads, writes) = (READS.contains(&name), WRITES.contains(&name));
    if !is_gorm(&path) || !(reads || writes) {
        return Gorm::None;
    }
    let mut before = Before::default();
    if let Some(Step::Select(on, _)) = values.index.step(function, call.callee) {
        chain(values, function, *on, &mut before, &mut HashSet::new());
    }
    let arg = |at: usize| {
        let at = call.args.get(at).copied().flatten()?;
        values.ty(function, at).and_then(|ty| row(values, ty))
    };
    let dest = if NO_ROW.contains(&name) { None } else { arg(0) };
    let model = before.model.or(dest);
    let named = |ty: usize| {
        let (table, by_name) = table_name(values, ty)?;
        Some((table, by_name || migrated.contains(&ty)))
    };
    let own = match before.table {
        Some(table) => {
            // `Table("books b")`: the first word is the name.
            let table = table.split_whitespace().next().unwrap_or_default();
            // `Table("(?) AS q", inner)` has the tables of the inner one.
            if table.starts_with('(') {
                return Gorm::None;
            }
            if is_fixed(table) && !table.is_empty() {
                Some((table.trim_matches(['`', '"']).to_owned(), false))
            } else {
                None
            }
        }
        None if before.raw => return Gorm::None,
        None => model.and_then(named),
    };
    let Some((table, proven)) = own else {
        return Gorm::Open;
    };
    let mut found = Vec::new();
    for (is, access) in [(reads, TableAccess::Read), (writes, TableAccess::Write)] {
        if is {
            found.push(Used {
                table: table.clone(),
                access,
                proven,
            });
        }
    }
    // `Preload("Author")` reads the table of the field.
    for load in before.loads.iter().filter(|_| reads) {
        let mut ty = model;
        for field in load.split('.') {
            ty = ty.and_then(|ty| field_row(values, ty, field));
            if let Some((table, proven)) = ty.and_then(named) {
                found.push(Used {
                    table,
                    access: TableAccess::Read,
                    proven,
                });
            }
        }
    }
    Gorm::Used(found)
}

fn field_row(values: &Values<'_, '_>, ty: usize, name: &str) -> Option<usize> {
    match values.index.member(&Ty::Own(ty), name)? {
        super::index::Member::Field(_, ty) => row(values, ty?),
        _ => None,
    }
}

/// Reads the calls before a call, up to the database.
fn chain(
    values: &Values<'_, '_>,
    function: usize,
    at: At,
    before: &mut Before,
    seen: &mut HashSet<(usize, At)>,
) {
    if seen.len() > CHAIN || !seen.insert((function, at)) {
        return;
    }
    match values.index.step(function, at) {
        Some(Step::Variable(own)) => {
            for own in own {
                chain(values, function, *own, before, seen);
            }
        }
        Some(Step::Call(call)) => {
            let value = values.value(function, call.callee);
            if let Value::Function(own) = value {
                // `sorted(db.Model(&Book{}))`, or a function with the model.
                let is_db = |at: &&At| matches!(values.ty(function, **at), Some(Ty::Lib(path, _)) if is_gorm(&path));
                for arg in call.args.iter().flatten().filter(is_db) {
                    chain(values, function, *arg, before, seen);
                }
                for at in &values.index.functions[own].item.gives {
                    chain(values, own, *at, before, seen);
                }
                return;
            }
            if !is_call(&value) {
                return;
            }
            let Some(Step::Select(on, name)) = values.index.step(function, call.callee) else {
                return;
            };
            let arg = call.args.first().copied().flatten();
            match (name.as_str(), arg) {
                ("Model", Some(arg)) => {
                    let ty = values.ty(function, arg).and_then(|ty| row(values, ty));
                    before.model = before.model.or(ty);
                }
                ("Table", Some(arg)) => {
                    let text = values.text(function, arg);
                    before.table.get_or_insert(text);
                }
                ("Raw", _) => before.raw = true,
                ("Preload" | "Joins", Some(arg)) => {
                    let text = values.text(function, arg);
                    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '.' | '_');
                    if text.chars().all(is_name) {
                        before.loads.push(text);
                    }
                }
                _ => {}
            }
            chain(values, function, *on, before, seen);
        }
        _ => {}
    }
}
