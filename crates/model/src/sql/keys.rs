//! The foreign keys that a table has now (36c), after each statement of the
//! migrations. A key that perhaps runs is not sure: the card does not show it
//! and says that the list can be incomplete.

use super::columns::Statement;
use super::words::Word;
use super::{name, skip};
use crate::{HOLE, TableColumns};

/// One foreign key. Each name is in small letters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Key {
    name: String,
    columns: Vec<String>,
    pub to: String,
    /// None in the text: the key goes to the primary key.
    to_columns: Vec<String>,
    pub is_sure: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Keys {
    pub list: Vec<Key>,
    /// True when a statement can add a key and its text is not fixed.
    pub is_open: bool,
}

/// What `CASCADE` removes: also the keys of other tables that go to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Cascade {
    Column(String),
    Rule,
}

/// The most bytes of a name in PostgreSQL: it makes a longer one shorter.
const NAME: usize = 63;

fn small(words: &[Word], at: usize) -> Option<String> {
    name(words, at).map(str::to_ascii_lowercase)
}

/// `REFERENCES shop.books (id)`: the table and its columns.
fn target(own: Statement<'_>) -> Option<(String, Vec<String>)> {
    own.written(1)?;
    let columns = own.from(2).inside().map(|(inside, _)| {
        let names = inside.words().iter().filter_map(Word::name);
        names.map(str::to_ascii_lowercase).collect()
    });
    Some((small(own.words(), 1)?, columns.unwrap_or_default()))
}

impl Keys {
    fn push(&mut self, table: &str, own: Option<String>, columns: Vec<String>, to: Statement<'_>) {
        let Some((to, to_columns)) = target(to) else {
            self.is_open = true;
            return;
        };
        let columns_text = columns.join("_");
        self.list.push(Key {
            name: own.unwrap_or_else(|| format!("{table}_{columns_text}_fkey")),
            columns,
            to,
            to_columns,
            is_sure: true,
        });
    }

    /// `CONSTRAINT x FOREIGN KEY (a) REFERENCES b (c)`, or another rule.
    fn rule(&mut self, table: &str, part: Statement<'_>) {
        let words = part.words();
        let is_named = part.has(0, &["constraint"]);
        let own = is_named.then(|| small(words, 1)).flatten();
        let at = if is_named { 2 } else { 0 };
        if !part.has(at, &["foreign", "key"]) {
            return;
        }
        // MySQL can name the index before the columns.
        let start = at + 2 + usize::from(name(words, at + 2).is_some());
        match part.from(start).inside() {
            Some((columns, to)) if to.has(0, &["references"]) => {
                let columns = columns.words().iter().filter_map(Word::name);
                let columns = columns.map(str::to_ascii_lowercase).collect();
                self.push(table, own, columns, to);
            }
            _ => self.is_open = true,
        }
    }

    /// `book_id INT CONSTRAINT x REFERENCES books (id)`.
    fn column(&mut self, table: &str, part: Statement<'_>) {
        let (words, mut depth) = (part.words(), 0_usize);
        for (at, word) in words.iter().enumerate().skip(1) {
            match word {
                Word::Sign('(') => depth += 1,
                Word::Sign(')') => depth = depth.saturating_sub(1),
                _ if depth == 0 && word.is("references") => {
                    let is_named = at > 2 && words[at - 2].is("constraint");
                    let own = is_named.then(|| small(words, at - 1)).flatten();
                    let columns = small(words, 0).into_iter().collect();
                    self.push(table, own, columns, part.from(at));
                }
                _ => {}
            }
        }
    }

    /// The keys of `CREATE TABLE`, from the name of the table.
    pub(super) fn made(own: Statement<'_>) -> Keys {
        let mut keys = Keys::default();
        let table = small(own.words(), 0).unwrap_or_default();
        let Some((inside, after)) = own.from(1).inside() else {
            // A copy of a table has no keys, a part of one has them.
            keys.is_open = !own.has(1, &["as"]);
            return keys;
        };
        let is_mysql = after.words().iter().any(|word| word.is("engine"));
        for part in inside.parts() {
            keys.is_open |= part.has_hole();
            if part.is_rule() {
                keys.rule(&table, part);
            } else {
                let before = keys.list.len();
                keys.column(&table, part);
                // MySQL reads `REFERENCES` in a column and makes no key.
                for key in keys.list.iter_mut().skip(before) {
                    key.is_sure = !is_mysql;
                }
            }
        }
        keys
    }

    /// One action of `ALTER TABLE`, before `columns` has it.
    pub(super) fn change(
        &mut self,
        table: &str,
        action: Statement<'_>,
        columns: &TableColumns,
    ) -> Option<Cascade> {
        let words = action.words();
        let after = skip(words, 1, &["column"]);
        let has_word = after > 1;
        let rest = action.from(after);
        let is_cascade = words.last().is_some_and(|word| word.is("cascade"));
        if action.has(0, &["add"]) {
            self.is_open |= action.has_hole();
            if !has_word && rest.is_rule() {
                self.rule(table, rest);
                return None;
            }
            let start = skip(rest.words(), 0, &["if", "not", "exists"]);
            let rest = rest.from(start);
            let inside = rest.inside();
            for part in inside.map_or(vec![rest], |(inside, _)| inside.parts()) {
                let own = small(part.words(), 0).unwrap_or_default();
                let is_there = |own: &str| {
                    let mut all = columns.list.iter();
                    all.any(|column| column.name.eq_ignore_ascii_case(own))
                };
                if start == 0 || !is_there(&own) {
                    self.column(table, part);
                }
            }
        } else if action.has(0, &["drop"]) {
            if !has_word && rest.is_rule() {
                let at = skip(rest.words(), 1, &["key", "if", "exists"]);
                if !rest.has(0, &["primary"]) && !rest.has(0, &["check"]) {
                    self.drop_named(small(rest.words(), at).as_deref());
                }
                return is_cascade.then_some(Cascade::Rule);
            }
            let start = skip(rest.words(), 0, &["if", "exists"]);
            let own = small(rest.words(), start)?;
            self.list.retain(|key| !key.columns.contains(&own));
            return is_cascade.then_some(Cascade::Column(own));
        } else if action.has(0, &["rename"]) || action.has(0, &["change"]) {
            let is_rule = !has_word && rest.has(0, &["constraint"]) && rest.words().len() > 3;
            let rest = rest.from(usize::from(is_rule));
            let to = 1 + usize::from(rest.has(1, &["to"]));
            let (old, new) = (small(rest.words(), 0)?, small(rest.words(), to)?);
            for key in &mut self.list {
                if is_rule && key.name == old {
                    key.name.clone_from(&new);
                }
                for own in key
                    .columns
                    .iter_mut()
                    .filter(|own| !is_rule && **own == old)
                {
                    own.clone_from(&new);
                }
            }
        }
        None
    }

    /// `DROP CONSTRAINT x`. The name of each key is known, so another name is
    /// the one of another rule, but for the names that a database makes in
    /// its own way.
    pub(super) fn drop_named(&mut self, own: Option<&str>) {
        let Some(own) = own.filter(|own| !own.contains(HOLE)) else {
            return self.none_is_sure();
        };
        let before = self.list.len();
        self.list.retain(|key| key.name != own);
        let is_made = |key: &Key| {
            // PostgreSQL 11 names a key by its first column only, and each
            // version gives a number to the second key with one name.
            let is_old = key.columns.len() > 1 && own.contains("_fkey");
            is_old || key.name.len() > NAME || own.starts_with(&key.name)
        };
        // MySQL and SQL Server.
        let is_of_another = own.contains("_ibfk_") || own.starts_with("fk__");
        if before == self.list.len() && (is_of_another || self.list.iter().any(is_made)) {
            self.none_is_sure();
        }
    }

    pub(super) fn none_is_sure(&mut self) {
        for key in &mut self.list {
            key.is_sure = false;
        }
    }

    /// Keeps as sure only the keys that both have: the code does not say
    /// which one is there.
    pub(super) fn join(&mut self, other: Keys) {
        for key in &mut self.list {
            key.is_sure &= other.list.contains(key);
        }
        for mut key in other.list {
            if !self.list.contains(&key) {
                key.is_sure = false;
                if !self.list.contains(&key) {
                    self.list.push(key);
                }
            }
        }
        self.is_open |= other.is_open;
    }

    /// `CASCADE` of the table `to` removes the keys that need this.
    pub(super) fn cascade(&mut self, to: &str, own: &Cascade) {
        let is_gone = |key: &Key| match own {
            Cascade::Column(column) => key.to_columns.contains(column),
            Cascade::Rule => false,
        };
        self.list.retain(|key| key.to != to || !is_gone(key));
        for key in self.list.iter_mut().filter(|key| key.to == to) {
            key.is_sure &= *own != Cascade::Rule && !key.to_columns.is_empty();
        }
    }
}
