//! The table of each model of a Rails app (33f). It is certain when
//! `self.table_name =` says it, or when a schema in `db/` has the table with
//! the name that Rails gives to the class. Else the reader says nothing.

use std::collections::BTreeSet;

use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{Place, ReaderError, Stop, TableAccess, TableFact};

use crate::associations::is_model;
use crate::child::{Kind, RbFiles, Read};
use crate::index::{Index, underscore};
use crate::parse::{Decl, SettingKind};
use crate::paths::{at_or_below, below, in_folder};
use crate::run::Run;
use crate::word::is_rails;

const RECORD: &str = "ActiveRecord::Base";
/// The most base classes above a class that count.
const BASES: usize = 16;

/// The tables of the models of each Rails app: `kept` are the files of each
/// App, with its index and its inflection rules.
///
/// # Errors
///
/// `ReadFailed` when a schema cannot be read.
pub(crate) fn of_apps(
    repo: &[String],
    run: &Run,
    kept: &[Vec<&str>],
    index: &[Index],
    rules: &[Inflections],
    files: &mut RbFiles,
) -> Result<Vec<TableFact>, ReaderError> {
    let mut all = Vec::new();
    for (at, app) in run.apps.list.iter().enumerate() {
        if is_rails(run.words[at].word) {
            let own = tables(repo, &app.folder, &kept[at], &index[at], &rules[at], files)?;
            all.extend(own);
        }
    }
    Ok(all)
}

/// The tables of one App.
fn tables(
    repo: &[String],
    folder: &str,
    kept: &[&str],
    index: &Index,
    rules: &Inflections,
    files: &mut RbFiles,
) -> Result<Vec<TableFact>, ReaderError> {
    let known = known(repo, folder, files)?;
    let files = &*files;
    let finder = Finder {
        files,
        index,
        rules,
        known: &known,
    };
    let mut found = Vec::new();
    for path in kept.iter().filter(|path| is_model(folder, path)) {
        let decls = files.code(path).map_or(&[][..], |file| &file.decls);
        for decl in decls.iter().filter(|decl| decl.superclass.is_some()) {
            let Some(Some((table, line))) = finder.record(path, decl, 0) else {
                continue;
            };
            for access in [TableAccess::Read, TableAccess::Write] {
                found.push(TableFact {
                    from: Stop::file(path),
                    table: table.clone(),
                    access,
                    sure: true,
                    place: Place::line(path, line),
                });
            }
        }
    }
    found.sort();
    found.dedup();
    Ok(found)
}

/// The tables of `db/*schema.rb` and `db/*structure.sql`.
fn known(
    repo: &[String],
    folder: &str,
    files: &mut RbFiles,
) -> Result<BTreeSet<String>, ReaderError> {
    let db = in_folder(folder, "db");
    let mut known = BTreeSet::new();
    for path in repo.iter().filter(|path| at_or_below(&db, path)) {
        let name = below(&db, path);
        let is_schema = name.ends_with("schema.rb") || name.ends_with("structure.sql");
        if is_schema
            && !name.contains('/')
            && let Read::Tables(tables) = files.read(path, Kind::Schema)?
        {
            known.extend(tables.iter().cloned());
        }
    }
    Ok(known)
}

/// The table of a class below Active Record, with the line that says it.
type Record = Option<(String, u32)>;

struct Finder<'a> {
    files: &'a RbFiles,
    index: &'a Index,
    rules: &'a Inflections,
    known: &'a BTreeSet<String>,
}

impl Finder<'_> {
    /// `None` for a class that is not below Active Record.
    fn record(&self, path: &str, decl: &Decl, depth: usize) -> Option<Record> {
        let base = decl.superclass.as_deref()?;
        let file = self.files.code(path)?;
        // A class with the table of its base class is one kind of its rows.
        let above = if base.trim_start_matches("::") == RECORD {
            None
        } else if depth < BASES {
            let (path, up) = self.base(decl, base)?;
            self.record(path, up, depth + 1)?
        } else {
            return None;
        };
        let own = file.settings.iter().find_map(|setting| {
            let name = file.nestings[setting.nesting as usize].first();
            match &setting.kind {
                SettingKind::Table(table) if name == Some(&decl.name) => {
                    Some(table.clone().map(|table| (table, setting.line)))
                }
                _ => None,
            }
        });
        let table = match own {
            Some(own) => own,
            None => above
                .map(|(table, _)| table)
                .or_else(|| self.by_name(&decl.name))
                .map(|table| (table, decl.line)),
        };
        Some(table)
    }

    /// The class that a class names after `<`.
    fn base(&self, decl: &Decl, base: &str) -> Option<(&str, &Decl)> {
        let outer = decl.name.rsplit_once("::");
        let outer = outer.map(|(outer, _)| outer.to_owned());
        let to = self.index.resolve(base, outer.as_slice())?;
        let last = |name: &str| name.rsplit("::").next().map(str::to_owned);
        let up = self.files.code(to)?.decls.iter().find(|up| {
            up.superclass.is_some() && up.name != decl.name && last(&up.name) == last(base)
        })?;
        Some((to, up))
    }

    /// The table with the name that Rails gives to a class: `Bike` has
    /// `bikes`; `Admin::User` has `users`, or `admin_users` when its module
    /// has a prefix. With the two in the schema, nothing is certain.
    fn by_name(&self, class: &str) -> Option<String> {
        let (outer, own) = class.rsplit_once("::").unwrap_or(("", class));
        let own = self.rules.plural(&underscore(own));
        let mut names = vec![own.clone()];
        if !outer.is_empty() {
            let outer: Vec<String> = outer.split("::").map(underscore).collect();
            names.push(format!("{}_{own}", outer.join("_")));
        }
        names.retain(|name| self.known.contains(name));
        match names.as_slice() {
            [only] => Some(only.clone()),
            _ => None,
        }
    }
}
