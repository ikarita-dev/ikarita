//! The columns that a table has now (36b): the ones of `CREATE TABLE`, and
//! then each `ALTER TABLE` in the order of the migrations. A statement that
//! this code cannot read makes the list open: it can be incomplete.

use std::ops::Range;

use super::words::Word;
use super::{name, skip, starts};
use crate::{HOLE, TableColumn, TableColumns};

/// The words of one statement, with the place of each one in the text.
#[derive(Clone, Copy)]
pub(super) struct Statement<'t> {
    text: &'t str,
    words: &'t [Word],
    at: &'t [Range<usize>],
}

/// The words that start a rule of a table, never a column.
const RULES: [&str; 5] = ["constraint", "primary", "unique", "foreign", "check"];
/// The same, but a column can also have this name: `key text`.
const PERHAPS_RULES: [&str; 6] = ["key", "index", "fulltext", "spatial", "exclude", "period"];
/// The words after the type of a column.
const AFTER_TYPE: [&str; 27] = [
    "not",
    "null",
    "default",
    "primary",
    "unique",
    "references",
    "check",
    "constraint",
    "collate",
    "generated",
    "as",
    "auto_increment",
    "autoincrement",
    "identity",
    "comment",
    "on",
    "storage",
    "compression",
    "key",
    "first",
    "after",
    "using",
    "charset",
    "stored",
    "virtual",
    "invisible",
    "deferrable",
];
/// The actions of `ALTER TABLE` that change no column.
const NO_COLUMN: [&str; 19] = [
    "enable",
    "disable",
    "validate",
    "owner",
    "set",
    "reset",
    "cluster",
    "replica",
    "force",
    "no",
    "engine",
    "comment",
    "attach",
    "detach",
    "convert",
    "auto_increment",
    "default",
    "character",
    "collate",
];

impl<'t> Statement<'t> {
    /// The statement at the start of the words, to its `;`.
    pub(super) fn first(text: &'t str, words: &'t [Word], at: &'t [Range<usize>]) -> Self {
        let end = words.iter().position(|word| *word == Word::Sign(';'));
        Statement { text, words, at }.part(0..end.unwrap_or(words.len()))
    }

    pub(super) fn words(self) -> &'t [Word] {
        self.words
    }

    /// True when a part of the text is a value of the code.
    pub(super) fn has_hole(self) -> bool {
        let all = self.at.first().zip(self.at.last());
        all.is_some_and(|(first, last)| self.text[first.start..last.end].contains(HOLE))
    }

    fn part(self, own: Range<usize>) -> Self {
        Statement {
            text: self.text,
            words: &self.words[own.clone()],
            at: &self.at[own],
        }
    }

    pub(super) fn from(self, start: usize) -> Self {
        self.part(start.min(self.words.len())..self.words.len())
    }

    /// The parts between the commas that are in no parentheses.
    pub(super) fn parts(self) -> Vec<Self> {
        let (mut found, mut depth, mut start) = (Vec::new(), 0_usize, 0);
        for (at, word) in self.words.iter().enumerate() {
            match word {
                Word::Sign('(') => depth += 1,
                Word::Sign(')') => depth = depth.saturating_sub(1),
                Word::Sign(',') if depth == 0 => {
                    found.push(self.part(start..at));
                    start = at + 1;
                }
                _ => {}
            }
        }
        found.push(self.from(start));
        found
    }

    /// The words in the parentheses at the start, and the ones after them.
    pub(super) fn inside(self) -> Option<(Self, Self)> {
        let mut depth = 0_usize;
        for (at, word) in self.words.iter().enumerate() {
            match word {
                Word::Sign('(') => depth += 1,
                Word::Sign(')') => depth = depth.checked_sub(1)?,
                _ => {}
            }
            if depth == 0 {
                return (at > 0).then(|| (self.part(1..at), self.from(at + 1)));
            }
        }
        None
    }

    /// The name at this place, as the code writes it.
    pub(super) fn written(self, at: usize) -> Option<&'t str> {
        self.words.get(at)?.name()?;
        let own = self.text.get(self.at.get(at)?.clone())?;
        (!own.contains(HOLE)).then_some(own)
    }

    /// The words that start the text are these ones, after `at`.
    pub(super) fn has(self, at: usize, own: &[&str]) -> bool {
        starts(self.words.get(at..).unwrap_or_default(), own)
    }

    fn is_one_of(self, own: &[&str]) -> bool {
        let first = self.words.first();
        first.is_some_and(|word| own.iter().any(|own| word.is(own)))
    }

    /// True for a rule of the table, which is no column.
    pub(super) fn is_rule(self) -> bool {
        if self.is_one_of(&RULES) {
            return true;
        }
        // `KEY by_member (member_id)` is a rule, `key varchar(20)` is not.
        let next = 1 + usize::from(!matches!(self.words.get(1), Some(Word::Sign('('))));
        let names = matches!(self.words.get(next), Some(Word::Sign('(')))
            && matches!(self.words.get(next + 1), Some(Word::Name(..)));
        let more = ["key", "index", "using", "for"];
        self.is_one_of(&PERHAPS_RULES)
            && (names
                || more
                    .iter()
                    .any(|own| self.has(1, &[own]) || self.has(2, &[own])))
    }

    /// The type at the start, as the code writes it, with no comment in it.
    fn kind(self) -> String {
        let (mut found, mut depth, mut last) = (String::new(), 0_usize, 0);
        for (at, word) in self.words.iter().enumerate() {
            let is_end =
                AFTER_TYPE.iter().any(|own| word.is(own)) || self.has(at, &["character", "set"]);
            if depth == 0 && is_end {
                break;
            }
            match word {
                Word::Sign('(') => depth += 1,
                Word::Sign(')') => depth = depth.saturating_sub(1),
                _ => {}
            }
            let own = &self.at[at];
            if at > 0 && own.start > last {
                found.push(' ');
            }
            found.push_str(&self.text[own.clone()]);
            last = own.end;
        }
        found
    }

    fn column(self) -> Option<TableColumn> {
        let written = self.written(0)?.to_owned();
        let kind = self.from(1).kind();
        (!kind.contains(HOLE)).then(|| TableColumn {
            name: self.words[0].name().unwrap_or_default().to_owned(),
            written,
            kind,
        })
    }

    /// The columns of `CREATE TABLE`, from the name of the table.
    pub(super) fn made(self) -> Option<TableColumns> {
        let mut own = TableColumns {
            table: self.written(0)?.to_owned(),
            list: Vec::new(),
            is_open: false,
        };
        let Some((inside, after)) = self.from(1).inside() else {
            // `AS SELECT`, `PARTITION OF`, or a text that ends too early.
            own.is_open = true;
            return Some(own);
        };
        for part in inside.parts() {
            if part.is_rule() || part.words.is_empty() {
                continue;
            }
            match part.column().filter(|_| !part.has(0, &["like"])) {
                Some(column) => own.list.push(column),
                None => own.is_open = true,
            }
        }
        // More columns come from another table or from a query.
        let more = ["inherits", "as", "select", "like"];
        own.is_open |= after
            .words
            .iter()
            .any(|word| more.iter().any(|own| word.is(own)));
        Some(own)
    }

    /// One action of `ALTER TABLE`.
    pub(super) fn change(self, own: &mut TableColumns) {
        if self.apply(own).is_none() {
            own.is_open = true;
        }
    }

    /// None for an action that this code cannot read.
    fn apply(self, own: &mut TableColumns) -> Option<()> {
        let after = skip(self.words, 1, &["column"]);
        let has_word = after > 1;
        let rest = self.from(after);
        let place = |own: &TableColumns, name: &str| {
            own.list
                .iter()
                .position(|column| column.name.eq_ignore_ascii_case(name))
        };
        if self.has(0, &["add"]) {
            if !has_word && rest.is_rule() {
                return Some(());
            }
            let start = skip(rest.words, 0, &["if", "not", "exists"]);
            let rest = rest.from(start);
            // `ADD (a INT, b INT)`.
            let all = rest
                .inside()
                .map_or(vec![rest], |(inside, _)| inside.parts());
            for column in all {
                let column = column.column()?;
                match place(own, &column.name) {
                    None => own.list.push(column),
                    Some(at) if start > 0 || own.list[at] == column => {}
                    Some(_) => return None,
                }
            }
            return Some(());
        }
        if self.has(0, &["drop"]) {
            let rules = [&RULES[..], &PERHAPS_RULES[..], &["partition"]].concat();
            if !has_word && rest.words.len() > 1 && rest.is_one_of(&rules) {
                return Some(());
            }
            let start = skip(rest.words, 0, &["if", "exists"]);
            let at = place(own, name(rest.words, start)?);
            if let Some(at) = at {
                own.list.remove(at);
            }
            return (at.is_some() || start > 0).then_some(());
        }
        if self.has(0, &["rename"]) {
            if !has_word && rest.words.len() > 3 && rest.is_one_of(&["constraint", "index", "key"])
            {
                return Some(());
            }
            let to = rest.has(1, &["to"]).then(|| rest.from(2))?;
            let at = place(own, name(rest.words, 0)?)?;
            own.list[at].written = to.written(0)?.to_owned();
            own.list[at].name = to.words[0].name()?.to_owned();
            return Some(());
        }
        if self.has(0, &["change"]) || self.has(0, &["modify"]) {
            let at = place(own, name(rest.words, 0)?)?;
            own.list[at] = rest.from(usize::from(self.has(0, &["change"]))).column()?;
            return Some(());
        }
        if self.has(0, &["alter"]) {
            if !has_word && rest.is_one_of(&["constraint", "index"]) {
                return Some(());
            }
            let to = rest.from(1);
            let start = match () {
                () if to.has(0, &["type"]) => 1,
                () if to.has(0, &["set", "data", "type"]) => 3,
                () if to.is_one_of(&["set", "drop", "add", "reset", "restart"]) => return Some(()),
                // `ALTER COLUMN hits BIGINT`, SQL Server.
                () => 0,
            };
            let at = place(own, name(rest.words, 0)?)?;
            let kind = to.from(start).kind();
            if kind.is_empty() || kind.contains(HOLE) {
                return None;
            }
            own.list[at].kind = kind;
            return Some(());
        }
        self.is_one_of(&NO_COLUMN).then_some(())
    }
}

/// The name of a table after `RENAME TO`: it stays in its schema.
pub(super) fn renamed(from: &str, to: &str) -> String {
    match from.rsplit_once('.') {
        Some((schema, _)) if !to.contains('.') => format!("{schema}.{to}"),
        _ => to.to_owned(),
    }
}
