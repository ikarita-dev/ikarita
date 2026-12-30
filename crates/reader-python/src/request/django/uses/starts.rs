//! The start of a query of Django, and the last call of its chain: it says if
//! the query reads its rows (33m).

use ikarita_model::TableAccess::Read;

use super::super::kinds::Kind;
use super::Reader;
use crate::request::code::{Bound, Value};
use crate::request::outline::Ex;

/// The names of the calls after a set: the first one, and the last one.
#[derive(Clone, Copy)]
pub(super) struct Chain<'r> {
    pub first: &'r str,
    pub last: &'r str,
}

/// The methods of a relation that change which rows it joins.
pub(super) const JOINS: [&str; 8] = [
    "aadd", "aclear", "add", "aremove", "aset", "clear", "remove", "set",
];
/// The last call of a chain that writes and reads no row.
pub(super) const ONLY_WRITES: [&str; 12] = [
    "abulk_create",
    "abulk_update",
    "acreate",
    "adelete",
    "aupdate",
    "bulk_create",
    "bulk_update",
    "create",
    "create_superuser",
    "create_user",
    "delete",
    "update",
];

impl<'r> Reader<'_, 'r> {
    /// `ACTIVE = Check.objects.filter(…)` at the top of a file.
    pub(super) fn constant(&mut self, ex: &'r Ex, line: u32) {
        if let Some(Value::Bound(Bound {
            value: Some(Ex::Call(_)),
            scope,
            each: false,
            ..
        })) = self.kinds.code.value(ex, self.scope, 0)
            && scope.at == 0
            && self.scope.at != 0
            && let Some(Kind::Set(model)) = self.of(ex)
        {
            self.add(model, Read, line);
        }
    }

    /// The start of a query. The last call of its chain says if it reads.
    pub(super) fn start(
        &mut self,
        model: usize,
        between: Option<usize>,
        line: u32,
        chain: Option<Chain<'r>>,
    ) {
        if let Some(Chain { first, last }) = chain {
            if first != "get_queryset" && self.kinds.method(Kind::Set(model), first).is_some() {
                // The method of the app says what it does.
                return;
            }
            if last == "none" || JOINS.contains(&first) || ONLY_WRITES.contains(&last) {
                return;
            }
        }
        // A manager with a `get_queryset` of its own runs it for each query.
        if let Some(to) = self.kinds.method(Kind::Set(model), "get_queryset") {
            self.step(to, line);
        }
        self.add(model, Read, line);
        if let Some(between) = between {
            self.add(between, Read, line);
        }
    }
}
