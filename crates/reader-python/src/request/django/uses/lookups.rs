//! The tables that a query joins: `filter(project__owner=user)`,
//! `select_related("project")`.

use ikarita_model::TableAccess::Read;

use super::Reader;
use crate::request::code::Value;
use crate::request::outline::{Call, Ex};

/// The methods that get names of fields, or conditions.
const LOOKS: [&str; 26] = [
    "aaggregate",
    "aearliest",
    "aget",
    "aget_or_create",
    "aggregate",
    "alatest",
    "alias",
    "annotate",
    "aupdate_or_create",
    "complex_filter",
    "dates",
    "datetimes",
    "defer",
    "distinct",
    "earliest",
    "exclude",
    "filter",
    "get",
    "get_or_create",
    "latest",
    "only",
    "order_by",
    "prefetch_related",
    "select_related",
    "update_or_create",
    "values",
];
/// The ones whose arguments name what they give: `annotate(total=…)`.
const NAMES: [&str; 6] = [
    "aaggregate",
    "aggregate",
    "alias",
    "annotate",
    "values",
    "values_list",
];
/// The expressions of a query with the name of a field in them.
const FIELDS: [&str; 12] = [
    "ArrayAgg",
    "Avg",
    "Coalesce",
    "Count",
    "F",
    "Lower",
    "Max",
    "Min",
    "OrderBy",
    "Prefetch",
    "StringAgg",
    "Sum",
];
/// The ones with conditions.
const CONDITIONS: [&str; 3] = ["FilteredRelation", "Q", "When"];

/// The ends of a name that the key itself answers.
const OF_KEY: [&str; 5] = ["exact", "id", "in", "isnull", "pk"];

impl<'r> Reader<'_, 'r> {
    pub(super) fn lookups(&mut self, model: usize, name: &str, call: &'r Call) {
        if !LOOKS.contains(&name) && name != "values_list" {
            return;
        }
        let line = call.line;
        let brings = ["prefetch_related", "select_related"].contains(&name);
        for (own, value) in &call.named {
            if own != "defaults" && !NAMES.contains(&name) {
                self.path(model, own, true, line);
            }
            self.inner(model, value, line);
        }
        for ex in &call.args {
            match ex {
                Ex::Text(text, _) => self.path(model, text, !brings, line),
                ex => {
                    self.inner(model, ex, line);
                    self.told(model, ex, line);
                }
            }
        }
    }

    /// `filter(ready)`, and `ready = Q(shop__open=True)` before it.
    fn told(&mut self, model: usize, ex: &'r Ex, line: u32) {
        let Ex::Name(name) = ex else {
            return;
        };
        for own in self.kinds.code.binds(name, self.scope) {
            if let Value::Bound(own) = own
                && let Some(ex) = own.value.filter(|_| own.scope == self.scope && !own.each)
            {
                self.inner(model, ex, line);
            }
        }
    }

    /// The names inside `Q(…)`, `F(…)`, `Count(…)`.
    fn inner(&mut self, model: usize, ex: &'r Ex, line: u32) {
        if let Ex::Call(call) = ex {
            let name = call.callee.last();
            if FIELDS.contains(&name) {
                for ex in &call.args {
                    if let Ex::Text(text, _) = ex {
                        self.path(model, text, name != "Prefetch", line);
                    }
                }
            }
            if CONDITIONS.contains(&name) {
                for (own, _) in &call.named {
                    self.path(model, own, true, line);
                }
            }
            // Another query has models of its own.
            if matches!(call.callee, Ex::Field(..)) && self.of(ex).is_some() {
                return;
            }
        }
        for ex in ex.inner() {
            self.inner(model, ex, line);
        }
    }

    /// `project__owner__email`. The last name reads no table when the query
    /// only compares its key.
    fn path(&mut self, mut model: usize, text: &str, is_compared: bool, line: u32) {
        let mut parts = text
            .trim_start_matches('-')
            .split("__")
            .filter(|own| !own.is_empty())
            .peekable();
        while let Some(part) = parts.next() {
            let Some(own) = self.kinds.models.relation(model, part, true) else {
                return;
            };
            if let Some(between) = own.between {
                self.add(between, Read, line);
            }
            let mut rest = parts.clone();
            let is_last = match (rest.next(), rest.next()) {
                (None, _) => true,
                (Some(next), None) => OF_KEY.contains(&next),
                _ => false,
            };
            if !(is_last && is_compared && own.is_key) {
                self.add(own.to, Read, line);
            }
            model = own.to;
        }
    }
}
