use ikarita_model::Place;

use super::super::methods;
use super::limits::Limits;
use super::scope::{Goal, Scope};
use super::{Cake, Call};
use crate::cake::delimited;
use crate::parse::Value;

/// The routes of a resource: the name, the methods, true for a path with
/// the identifier, and the action.
const MAP: [(&str, &[&str], bool, &str); 5] = [
    ("index", &["GET"], false, "index"),
    ("create", &["POST"], false, "add"),
    ("view", &["GET"], true, "view"),
    ("update", &["PUT", "PATCH"], true, "edit"),
    ("delete", &["DELETE"], true, "delete"),
];

impl Cake<'_> {
    /// `resources('Orders', ['only' => …])`; gives the scope of the routes
    /// inside one item.
    pub(super) fn resources(
        &mut self,
        name: &str,
        options: Option<&Value>,
        place: &Place,
        scope: &Scope,
    ) -> Scope {
        let options = options.filter(|value| matches!(value, Value::List(_)));
        let get = |key: &str| options.and_then(|list| list.key(key));
        let sign = match get("inflect").and_then(Value::text) {
            Some("dasherize") => '-',
            Some("underscore") => '_',
            _ if self.old => '_',
            _ => '-',
        };
        let path = get("path").map_or_else(|| delimited(name, sign), Value::open);
        let mut goal = Goal {
            controller: Some(name.to_owned()),
            ..scope.goal(None)
        };
        if let Some(prefix) = get("prefix").and_then(Value::text) {
            goal.prefix = scope.deeper(prefix);
        }
        let only = get("only")
            .map(Value::texts)
            .filter(|only| !only.is_empty());
        let has = |name: &str| only.as_ref().is_none_or(|only| only.contains(&name));
        let id = if self.old { ":id" } else { "{id}" };
        let call = |limits| Call {
            place,
            scope,
            limits,
            class: None,
        };
        for (name, verbs, one, action) in MAP {
            if !has(name) {
                continue;
            }
            let given = get("actions").and_then(|actions| actions.key(name));
            goal.action = Some(given.and_then(Value::text).unwrap_or(action).to_owned());
            let verbs: Vec<String> = verbs.iter().map(|verb| (*verb).to_owned()).collect();
            let whole = if one {
                format!("/{path}/{id}")
            } else {
                format!("/{path}")
            };
            let limits = if one {
                Limits::identifier()
            } else {
                Limits::default()
            };
            self.connect(&whole, goal.clone(), verbs, call(limits));
        }
        for item in get("map").map_or(&[][..], Value::items) {
            let Some(name) = item.key.as_deref().filter(|name| has(name)) else {
                continue;
            };
            let end = item.value.key("path").map_or(name.to_owned(), Value::open);
            goal.action = item
                .value
                .key("action")
                .and_then(Value::text)
                .map(str::to_owned);
            let verbs = match item.value.key("method") {
                Some(method) => methods(Some(method)),
                None => vec!["GET".to_owned()],
            };
            let limits = Limits::identifier();
            self.connect(&format!("/{path}/{end}"), goal.clone(), verbs, call(limits));
        }
        let one = self.rules.singular(&delimited(name, '_'));
        let hole = if self.old {
            format!(":{one}_id")
        } else {
            format!("{{{one}_id}}")
        };
        let mut inner = scope.clone();
        inner.path = scope.join(&format!("/{path}/{hole}"));
        inner
    }
}
