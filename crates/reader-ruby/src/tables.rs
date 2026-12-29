//! The table of each model of a Rails app (33f). It is certain when
//! `self.table_name =` says it, or when a schema in `db/` has the table with
//! the name that Rails gives to the class. Else the reader says nothing.

use std::collections::BTreeSet;

use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{ModelTable, NotLookedFor, Place, ReaderError};

use crate::associations::is_model;
use crate::child::{Kind, RbFiles, Read};
use crate::entries::{NO_SCHEMA, entry};
use crate::index::{Index, underscore};
use crate::parse::{Decl, SettingKind};
use crate::paths::{at_or_below, below, in_folder};
use crate::run::Run;
use crate::word::{RAILS_APP, is_rails};

const RECORD: &str = "ActiveRecord::Base";
/// The most base classes above a class that count.
const BASES: usize = 16;

/// The tables of the models of each Rails app: `kept` are the files of each
/// App, with its index and its inflection rules. Also the entry of each app
/// that has models and no schema (39d).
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
) -> Result<(Vec<ModelTable>, Vec<NotLookedFor>), ReaderError> {
    let (mut all, mut entries) = (Vec::new(), Vec::new());
    for (at, app) in run.apps.list.iter().enumerate() {
        let word = run.words[at].word;
        if is_rails(word) {
            let (own, is_open) =
                tables(repo, &app.folder, &kept[at], &index[at], &rules[at], files)?;
            all.extend(own);
            if is_open && word == RAILS_APP {
                let unit = app.application.as_ref().map(|own| Place::file(&own.path));
                entries.push(entry(NO_SCHEMA, unit));
            }
        }
    }
    Ok((all, entries))
}

/// The tables of one App; true when a model has no table because the App has
/// no schema.
fn tables(
    repo: &[String],
    folder: &str,
    kept: &[&str],
    index: &Index,
    rules: &Inflections,
    files: &mut RbFiles,
) -> Result<(Vec<ModelTable>, bool), ReaderError> {
    let known = known(repo, folder, files)?;
    let files = &*files;
    let none = BTreeSet::new();
    let finder = Finder {
        files,
        index,
        rules,
        known: known.as_ref().unwrap_or(&none),
    };
    let mut is_open = false;
    let mut found = Vec::new();
    for path in kept.iter().filter(|path| is_model(folder, path)) {
        let decls = files.code(path).map_or(&[][..], |file| &file.decls);
        for decl in decls.iter().filter(|decl| decl.superclass.is_some()) {
            match finder.record(path, decl, 0) {
                Some(Some(table)) => found.push(ModelTable {
                    path: (*path).to_owned(),
                    table,
                }),
                // The base class of the models has no table of its own.
                Some(None) if decl.name != "ApplicationRecord" => is_open = known.is_none(),
                _ => {}
            }
        }
    }
    found.sort();
    found.dedup();
    Ok((found, is_open))
}

/// The tables of `db/*schema.rb` and `db/*structure.sql`; `None` with no such
/// file.
fn known(
    repo: &[String],
    folder: &str,
    files: &mut RbFiles,
) -> Result<Option<BTreeSet<String>>, ReaderError> {
    let db = in_folder(folder, "db");
    let mut known = None;
    for path in repo.iter().filter(|path| at_or_below(&db, path)) {
        let name = below(&db, path);
        let is_schema = name.ends_with("schema.rb") || name.ends_with("structure.sql");
        if is_schema && !name.contains('/') {
            let known = known.get_or_insert_with(BTreeSet::new);
            if let Read::Tables(tables) = files.read(path, Kind::Schema)? {
                known.extend(tables.iter().cloned());
            }
        }
    }
    Ok(known)
}

/// The table of a class below Active Record.
type Record = Option<String>;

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
            let (path, up) = self.base(path, decl, base)?;
            self.record(path, up, depth + 1)?
        } else {
            return None;
        };
        let own = file.settings.iter().find_map(|setting| {
            let name = file.nestings[setting.nesting as usize].first();
            match &setting.kind {
                SettingKind::Table(table) if name == Some(&decl.name) => Some(table.clone()),
                _ => None,
            }
        });
        let table = match own {
            Some(own) => own,
            None => above.or_else(|| self.by_name(&decl.name)),
        };
        Some(table)
    }

    /// The class that a class names after `<`.
    fn base(&self, path: &str, decl: &Decl, base: &str) -> Option<(&str, &Decl)> {
        let to = self.index.above(self.files.code(path)?, decl)?;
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
