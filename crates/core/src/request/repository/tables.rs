//! The tables that each App asks, and the words on the databases of the first
//! picture (33j). An App whose database is not known has no table here.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Part, Role, StableName};

use super::apps::{App, Apps};
use crate::build::CoreMap;
use crate::flow::{is_sql, mail_notes, service_word};
use crate::levels::{Level, part_folder};
use crate::request::inside::{asks, table_lines};
use crate::request::numbers::count;
use crate::request::outside::Notes;
use crate::request::work::Access;

/// The tables of one App, each with the number of the files that ask it.
type Tables = BTreeMap<String, Access>;

#[derive(Default)]
pub(super) struct Asked<'a> {
    apps: BTreeMap<&'a StableName, (&'a StableName, Tables)>,
    /// How many files ask each table of a database.
    files: BTreeMap<(&'a StableName, String), usize>,
}

impl<'a> Asked<'a> {
    pub(super) fn new(
        now: &'a CoreMap,
        all: &BTreeMap<&'a StableName, App<'a>>,
        parts: &BTreeMap<&'a StableName, &'a Part>,
        first: &'a Level,
    ) -> Self {
        let is_store = |name: &StableName| parts.get(name).is_some_and(|part| is_sql(part));
        let used = |app: &StableName| {
            let lines = first.lines.iter().filter(|line| !line.removed);
            let own = lines.filter(|line| line.from == *app).map(|line| &line.to);
            own.collect::<Vec<&StableName>>()
        };
        // The only database of the App, else the only one of the Apps that it
        // uses: with two, the code does not say which one has a table.
        let store = |app: &StableName| -> Option<&'a StableName> {
            let near = used(app);
            let own: BTreeSet<&StableName> =
                near.iter().copied().filter(|to| is_store(to)).collect();
            let found = match own.is_empty() {
                true => near
                    .iter()
                    .flat_map(|to| used(to))
                    .filter(|to| is_store(to))
                    .collect(),
                false => own,
            };
            let only = found.first().copied();
            only.filter(|_| found.len() == 1)
        };
        let folders: Vec<(String, &StableName)> = all
            .values()
            .filter(|app| !app.removed)
            .map(|app| (part_folder(app.part).join("/"), &app.part.name))
            .collect();
        let app_of = |path: &str| {
            let holds = |folder: &str| {
                let rest = path.strip_prefix(folder);
                folder.is_empty() || rest.is_some_and(|rest| rest.starts_with('/'))
            };
            let own = folders.iter().filter(|(folder, _)| holds(folder));
            own.max_by_key(|(folder, _)| folder.len()).map(|own| own.1)
        };
        let has_models = |app: &StableName| {
            ["ruby-", "php-"]
                .iter()
                .any(|own| app.as_str().starts_with(own))
        };
        let work = &now.work;
        let models = work.models.iter();
        let models = models.filter(|(path, _)| !work.asked.contains_key(*path));
        let models = models.filter(|(path, _)| app_of(path).is_some_and(has_models));
        let mut asked = Asked::default();
        let mut stores: BTreeMap<&StableName, Option<&StableName>> = BTreeMap::new();
        for (path, tables) in work.asked.iter().chain(models) {
            let Some(app) = app_of(path) else { continue };
            let Some(store) = *stores.entry(app).or_insert_with(|| store(app)) else {
                continue;
            };
            let own = &mut asked
                .apps
                .entry(app)
                .or_insert_with(|| (store, Tables::new()))
                .1;
            for (table, access) in tables {
                let one = own.entry(table.clone()).or_default();
                *one = one.and(*access);
                *asked.files.entry((store, table.clone())).or_default() += 1;
            }
        }
        asked
    }
}

impl Apps<'_> {
    /// What these Apps do with a table or a service.
    pub(super) fn word(&self, from: &[&StableName], to: &StableName) -> Option<String> {
        let part = self.parts.get(to)?;
        if part.role != Role::Data {
            return service_word(&part.word).map(str::to_owned);
        }
        if part.is_folder_part() {
            return Some("reads".to_owned());
        }
        let mut all = Tables::new();
        for (store, tables) in from.iter().filter_map(|app| self.asked.apps.get(app)) {
            for (table, access) in tables.iter().filter(|_| *store == to) {
                let own = all.entry(table.clone()).or_default();
                *own = own.and(*access);
            }
        }
        Some(asks(&all, false).unwrap_or_else(|| "asks".to_owned()))
    }

    /// The tables on each database, and the complete list for its card.
    pub(super) fn notes(&self) -> (Notes, Notes) {
        let mut stores: BTreeMap<&StableName, Tables> = BTreeMap::new();
        for (store, tables) in self.asked.apps.values() {
            let all = stores.entry(store).or_default();
            for (table, access) in tables {
                let own = all.entry(table.clone()).or_default();
                *own = own.and(*access);
            }
        }
        let mut notes: Notes = mail_notes(self.parts.values().copied()).collect();
        let mut lists = Notes::new();
        for (store, tables) in stores {
            let head = count(tables.len(), "table", "tables");
            let all: Vec<(&str, Access, usize)> = tables
                .iter()
                .map(|(name, access)| {
                    let files = self.asked.files.get(&(store, name.clone()));
                    (name.as_str(), *access, files.copied().unwrap_or(0))
                })
                .collect();
            let (lines, complete) = table_lines(head, &all);
            if complete[..] != lines[1..] {
                lists.insert(store.clone(), complete.join("\n"));
            }
            notes.insert(store.clone(), lines.join("\n"));
        }
        (notes, lists)
    }
}
