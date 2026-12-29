//! What the code says of the text of a query (33k): the text, nothing, or who
//! says it.

use ikarita_model::{HOLE, sql};

use super::super::code::{Bound, Id, Value};
use super::super::outline::{Call, Ex};
use super::Reach;
use super::tables::is_sql;

/// What the code says of the text of a query.
pub(super) enum Said {
    /// The text, or nothing that can be a query.
    Known,
    Unknown,
    /// A library builds it, as SQLAlchemy with `select(User)`: the words of
    /// the App name the library.
    Built,
    /// The parameter of a `lambda`: its calls say the text.
    Inside,
    /// The caller gives it: a parameter of a function, by its place.
    Given(Id, usize),
}

impl<'r> Reach<'_, 'r> {
    pub(super) fn said(&self, ex: &'r Ex, scope: Id, depth: usize) -> Said {
        match self.text_said(ex, scope, depth) {
            Said::Unknown if depth == 0 && self.is_query(ex, scope, 0) => Said::Built,
            own => own,
        }
    }

    fn text_said(&self, ex: &'r Ex, scope: Id, depth: usize) -> Said {
        if depth > 6 {
            return Said::Unknown;
        }
        match ex {
            // `[…]`, a `lambda`: no text.
            Ex::List(_) | Ex::Many(_) => return Said::Known,
            Ex::Name(name) => {
                let all = self.code.all_of(name, scope);
                let mut all = all.iter();
                if let Some((of, place)) = all.find_map(|own| match own {
                    Value::Parameter(of, place) => Some((*of, *place)),
                    _ => None,
                }) {
                    return Said::Given(of, place);
                }
                if self.code.value(ex, scope, 0).is_none() {
                    return Said::Inside;
                }
            }
            Ex::Sum(parts, _) => {
                if let Some(first @ Ex::Name(_)) = parts.first()
                    && let Said::Given(of, place) = self.said(first, scope, depth + 1)
                {
                    return Said::Given(of, place);
                }
            }
            _ => {}
        }
        let texts = self.code.texts(ex, scope);
        if !texts.iter().any(|text| text.trim_start().starts_with(HOLE)) {
            let is_open = texts
                .iter()
                .any(|text| is_sql(text) && sql::tables(&self.schema().with_ends(text)).open);
            return if is_open { Said::Unknown } else { Said::Known };
        }
        match ex {
            Ex::Call(call) => return self.said_by(call, scope, depth + 1),
            // `QUERY[1:-1]`.
            Ex::Index(on, _) => return self.said(on, scope, depth + 1),
            _ => {}
        }
        // `query = text("…")`.
        if let Ex::Name(_) | Ex::Field(..) = ex
            && let Some(Value::Bound(Bound {
                value: Some(value @ Ex::Call(_)),
                scope,
                each: false,
                ..
            })) = self.code.value(ex, scope, 0)
        {
            return self.said(value, scope, depth + 1);
        }
        Said::Unknown
    }

    /// The text that a call gives: `text("SELECT …")`, `SQL("…").format(…)`,
    /// `select(User).where(…)`.
    fn said_by(&self, call: &'r Call, scope: Id, depth: usize) -> Said {
        match self.code.value(&call.callee, scope, 0) {
            // A function of the app that gives a query.
            Some(Value::Function(id)) => {
                let gives = self.code.function(id).gives.first();
                return gives.map_or(Said::Unknown, |ex| self.said(ex, id, depth));
            }
            Some(Value::Lib(full)) => {
                let is_text = full.ends_with(".text");
                let library = full.split('.').next().unwrap_or_default();
                if !is_text && matches!(library, "sqlalchemy" | "sqlmodel") {
                    return Said::Built;
                }
            }
            _ => {
                if let Ex::Field(on, _) = &call.callee {
                    return self.said(on, scope, depth);
                }
            }
        }
        let text = call.args.first();
        text.map_or(Said::Unknown, |ex| self.said(ex, scope, depth))
    }
}
