//! SQL that is a text in SQL: `EXECUTE 'ALTER TABLE …'` (36b). It runs only
//! when its code says so, and a part of it can be a value.

use super::columns::Statement;
use super::words::placed;
use super::{name, skip};
use crate::TableColumns;

/// What `EXECUTE 'ALTER TABLE …'` can change.
pub(super) enum Changed {
    One(String),
    /// The name of the table is not in the text.
    Each,
}

/// The tables whose columns the SQL in a text of SQL can change. None when it
/// changes no column.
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
    let mut none = TableColumns {
        table: String::new(),
        list: Vec::new(),
        is_open: false,
    };
    all.from(action).change(&mut none);
    if !none.is_open && none.list.is_empty() {
        return None;
    }
    Some(match name(&words, at).filter(|_| action == at + 1) {
        Some(name) => Changed::One(name.to_ascii_lowercase()),
        None => Changed::Each,
    })
}
