//! The tables that point to another one (36c): what each statement of the
//! migrations does to the foreign keys, and the lists of now.

use std::collections::BTreeSet;

use super::Schema;
use super::columns::Statement;
use super::in_text::changed_by_text;
use super::made::Own;
use crate::TableRelations;

impl Schema {
    /// `ALTER TABLE` with no new name, from the word after the name of the
    /// table.
    pub(super) fn change(&mut self, table: &str, statement: Statement<'_>, is_in_code: bool) {
        let table = table.to_ascii_lowercase();
        let Some(own) = self.tables.get_mut(&table) else {
            return;
        };
        let Some(columns) = own.columns.as_mut() else {
            return;
        };
        let (before, keys) = (columns.list.clone(), own.keys.clone());
        let mut removed = Vec::new();
        for action in statement.parts() {
            removed.extend(own.keys.change(&table, action, columns));
            action.change(columns);
        }
        if is_in_code {
            columns.is_open |= columns.list != before;
            own.keys.join(keys);
        }
        for own in self.tables.values_mut() {
            let before = is_in_code.then(|| own.keys.clone());
            for removed in &removed {
                own.keys.cascade(&table, removed);
            }
            if let Some(before) = before {
                own.keys.join(before);
            }
        }
    }

    /// `CASCADE` removes the keys that go to the table. With no `CASCADE`,
    /// SQLite keeps them for the next table with this name.
    pub(super) fn drop_table(&mut self, name: Option<&str>, is_cascade: bool) {
        self.remove(name);
        if let Some(name) = name.filter(|_| is_cascade).map(str::to_ascii_lowercase) {
            for own in self.tables.values_mut() {
                own.keys.list.retain(|key| key.to != name);
            }
        }
    }

    /// The keys go to the table with its new name.
    pub(super) fn move_keys(&mut self, from: Option<&str>, to: Option<&str>) {
        let (Some(from), Some(to)) = (from, to) else {
            return;
        };
        let all = self.tables.values_mut().flat_map(|own| &mut own.keys.list);
        for key in all.filter(|key| key.to.eq_ignore_ascii_case(from)) {
            key.to = to.to_ascii_lowercase();
        }
    }

    /// `EXECUTE 'ALTER TABLE …'`: the code does not say if it runs.
    pub(super) fn open_when_code_writes_sql(&mut self, value: &str) {
        let Some(changed) = changed_by_text(value) else {
            return;
        };
        self.has_open_keys |= changed.keys.is_open;
        for (name, own) in &mut self.tables {
            if changed.table.as_ref().is_some_and(|table| table != name) {
                continue;
            }
            if let Some(columns) = own.columns.as_mut().filter(|_| changed.columns) {
                columns.is_open = true;
            }
            let before = own.keys.clone();
            if changed.drops_key {
                own.keys.drop_named(changed.key.as_deref());
            }
            own.keys.list.extend(changed.keys.list.iter().cloned());
            own.keys.join(before);
        }
    }

    /// None when no SQL text makes the table.
    pub(super) fn relations(&self, own: &Own) -> Option<TableRelations> {
        own.columns.as_ref()?;
        let name = own.name.to_ascii_lowercase();
        let mut found = TableRelations {
            is_open: self.has_open_keys || self.tables.values().any(|own| own.keys.is_open),
            ..TableRelations::default()
        };
        let (mut to, mut from) = (BTreeSet::new(), BTreeSet::new());
        for key in &own.keys.list {
            match self.tables.get(&key.to).filter(|_| key.is_sure) {
                Some(own) => drop(to.insert(own.name.clone())),
                None => found.is_open = true,
            }
        }
        for (other, own) in self.tables.iter().filter(|(other, _)| **other != name) {
            let mut keys = own.keys.list.iter().filter(|key| key.to == name);
            if keys.clone().any(|key| !key.is_sure) {
                found.is_open = true;
            }
            if keys.any(|key| key.is_sure) {
                from.insert(self.tables[other].name.clone());
            }
        }
        found.to = to.into_iter().collect();
        found.from = from.into_iter().collect();
        Some(found)
    }
}
