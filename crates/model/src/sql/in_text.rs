//! SQL that is a text in SQL: `EXECUTE 'ALTER TABLE …'` (36b). It runs only
//! when its code says so, and a part of it can be a value.

use super::columns::Statement;
use super::keys::Keys;
use super::words::{Word, placed};
use super::{name, skip};
use crate::TableColumns;

/// What `EXECUTE 'ALTER TABLE …'` can change.
pub(super) struct Changed {
    /// None when the name of the table is not in the text.
    pub table: Option<String>,
    pub columns: bool,
    /// The keys that it can add.
    pub keys: Keys,
    /// True when it can remove a key; the name when the text has it.
    pub drops_key: bool,
    pub key: Option<String>,
}

/// None for a text that changes no column and no foreign key.
pub(super) fn changed_by_text(value: &str) -> Option<Changed> {
    let own = value.strip_prefix('\'')?;
    let start = own.to_ascii_lowercase().find("alter table")?;
    let text = own.get(start..)?.trim_end_matches('\'');
    let (words, places) = placed(text);
    let all = Statement::first(text, &words, &places);
    let at = skip(&words, 2, &["if", "exists", "only"]);
    let actions = ["add", "drop", "rename", "alter", "change", "modify"];
    let after = words.get(at..).unwrap_or_default();
    let action = after
        .iter()
        .position(|word| actions.iter().any(|own| word.is(own)))
        .map_or(words.len(), |action| at + action);
    let table = name(&words, at).filter(|_| action == at + 1);
    let table = table.map(str::to_ascii_lowercase);
    let mut none = TableColumns {
        table: String::new(),
        list: Vec::new(),
        is_open: false,
    };
    let mut keys = Keys::default();
    let (mut drops_key, mut key) = (action == words.len(), None);
    for own in all.from(action).parts() {
        if own.has(0, &["drop"]) && (own.has(1, &["constraint"]) || own.has(1, &["foreign"])) {
            let at = skip(own.words(), 2, &["key", "if", "exists"]);
            // `%I` is the place of a value.
            let is_fixed = !matches!(own.words().get(at), Some(Word::Sign(_)));
            (drops_key, key) = (true, name(own.words(), at).filter(|_| is_fixed));
        }
        keys.change(table.as_deref().unwrap_or_default(), own, &none);
        own.change(&mut none);
    }
    let changed = Changed {
        columns: none.is_open || !none.list.is_empty(),
        key: key.map(str::to_ascii_lowercase),
        table,
        keys,
        drops_key,
    };
    let is_same = !changed.columns && !drops_key && changed.keys == Keys::default();
    (!is_same).then_some(changed)
}
