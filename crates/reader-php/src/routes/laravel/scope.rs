use super::super::Target;
use crate::parse::Value;

/// What the groups around a route give it.
#[derive(Clone, Debug, Default)]
pub(super) struct Scope {
    pub prefix: String,
    pub namespace: String,
    pub controller: Option<String>,
}

/// Two parts of a path with one `/` between them.
pub(super) fn joined(old: &str, new: &str) -> String {
    let (old, new) = (old.trim_matches('/'), new.trim_matches('/'));
    match (old.is_empty(), new.is_empty()) {
        (true, _) => new.to_owned(),
        (_, true) => old.to_owned(),
        _ => format!("{old}/{new}"),
    }
}

impl Scope {
    /// The scope inside a group with one more attribute.
    pub(super) fn with(&mut self, name: &str, value: &Value) {
        match name {
            "prefix" => self.prefix = joined(&self.prefix, &value.open()),
            "namespace" => {
                if let Some(text) = value.text() {
                    self.namespace = if self.namespace.is_empty() || text.starts_with('\\') {
                        text.trim_matches('\\').to_owned()
                    } else {
                        format!("{}\\{}", self.namespace, text.trim_matches('\\'))
                    };
                }
            }
            "controller" => {
                self.controller = match value {
                    Value::Class(name) => Some(name.clone()),
                    other => other.text().map(str::to_owned),
                };
            }
            _ => {}
        }
    }

    /// The code of a target.
    pub(super) fn target(&self, value: Option<&Value>) -> Target {
        match value {
            Some(Value::Closure(_)) => Target::App,
            Some(Value::Class(name)) => Target::Class(name.clone(), None),
            Some(Value::Text(_)) => value
                .and_then(Value::text)
                .map_or(Target::Unknown, |text| self.named(text)),
            Some(list @ Value::List(items)) => {
                if let Some(uses) = list.key("uses") {
                    return self.target(Some(uses));
                }
                match items.as_slice() {
                    [class, method, ..] => {
                        let method = method.value.text().map(str::to_owned);
                        match &class.value {
                            Value::Class(name) => Target::Class(name.clone(), method),
                            other => match other.text() {
                                Some(name) => Target::Class(name.to_owned(), method),
                                None => Target::Unknown,
                            },
                        }
                    }
                    [only] => match &only.value {
                        inner @ (Value::Closure(_) | Value::Class(_) | Value::Text(_)) => {
                            self.target(Some(inner))
                        }
                        _ => Target::Unknown,
                    },
                    [] => Target::Unknown,
                }
            }
            _ => Target::Unknown,
        }
    }

    /// `OrderController@show`, `show` in a group with a controller, or a
    /// class with one action.
    fn named(&self, text: &str) -> Target {
        let (class, method) = match (text.split_once('@'), &self.controller) {
            (Some((class, method)), _) => (class.to_owned(), Some(method.to_owned())),
            (None, Some(controller)) if !text.contains('\\') => {
                return Target::Class(controller.clone(), Some(text.to_owned()));
            }
            (None, _) => (text.to_owned(), None),
        };
        let class = if let Some(full) = class.strip_prefix('\\') {
            full.to_owned()
        } else if self.namespace.is_empty() || class.starts_with(&self.namespace) {
            class
        } else {
            format!("{}\\{class}", self.namespace)
        };
        Target::Class(class, method)
    }
}
