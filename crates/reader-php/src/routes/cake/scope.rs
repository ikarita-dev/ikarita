use crate::cake::delimited;
use crate::parse::{HOLE, Value};

/// How the route class of CakePHP writes the names of a controller and of
/// an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Class {
    /// `DashedRoute`: `/order-items/view-all`.
    Dashed,
    /// `InflectedRoute`: `/order_items/viewAll`.
    Inflected,
    /// `Route`: `/OrderItems/viewAll`.
    Plain,
}

impl Class {
    pub(super) fn of(value: Option<&Value>) -> Self {
        let name = match value {
            Some(Value::Class(name) | Value::Text(name)) => name.as_str(),
            _ => "",
        };
        match name.rsplit('\\').next().unwrap_or(name) {
            "DashedRoute" => Class::Dashed,
            "InflectedRoute" => Class::Inflected,
            _ => Class::Plain,
        }
    }

    /// The name of a class from the name that a route gives: the route class
    /// changes `order-items` into `OrderItems`.
    pub(super) fn class_name(self, name: &str) -> String {
        match self {
            Class::Dashed => camel(name, &['-']),
            Class::Inflected => camel(name, &['_']),
            Class::Plain => name.to_owned(),
        }
    }

    /// The name of a method from the name that a route gives.
    pub(super) fn method_name(self, name: &str) -> String {
        if self != Class::Dashed {
            return name.to_owned();
        }
        let name = camel(name, &['-', '_']);
        let mut chars = name.chars();
        chars.next().map_or(String::new(), |first| {
            first.to_lowercase().chain(chars).collect()
        })
    }

    /// True when the address of an action comes back as its name:
    /// `DashedRoute` reads `add-plant` and `add_plant` as `addPlant`, so no
    /// address reaches a method `add_plant`. Before CakePHP 4 the capital
    /// letters do not count.
    pub(super) fn reaches(self, action: &str, old: bool) -> bool {
        let name = self.method_name(action);
        name == action || old && name.eq_ignore_ascii_case(action)
    }

    pub(super) fn controller(self, name: &str) -> String {
        match self {
            Class::Dashed => delimited(name, '-'),
            Class::Inflected => delimited(name, '_'),
            Class::Plain => name.to_owned(),
        }
    }

    pub(super) fn action(self, name: &str) -> String {
        match self {
            Class::Dashed => delimited(name, '-'),
            _ => name.to_owned(),
        }
    }
}

/// The code that a route names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Goal {
    pub plugin: Option<String>,
    pub prefix: Option<String>,
    pub controller: Option<String>,
    pub action: Option<String>,
    /// True when the text of the code does not say the target.
    pub open: bool,
}

/// What the scopes around a route give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Scope {
    pub path: String,
    pub class: Class,
    goal: Goal,
}

/// The words between the signs, each with a capital letter and no sign.
fn camel(name: &str, signs: &[char]) -> String {
    name.split(signs)
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or(String::new(), |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect()
}

/// A prefix as a folder of controllers: `admin/my_area` is `Admin/MyArea`.
fn folder(prefix: &str) -> String {
    prefix
        .trim_matches('/')
        .split('/')
        .map(|piece| camel(piece, &['_', '-']))
        .collect::<Vec<_>>()
        .join("/")
}

/// The value of a key that names code: `Some(None)` for `null` and `false`.
fn named(options: Option<&Value>, key: &str) -> Option<Option<String>> {
    options?.key(key).map(|value| {
        value
            .text()
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    })
}

impl Scope {
    pub(super) fn new(class: Class) -> Self {
        Scope {
            path: "/".to_owned(),
            class,
            goal: Goal::default(),
        }
    }

    /// A path of the scope, as CakePHP joins them: it adds no `/`. A path
    /// with no `/` at its start answers no request.
    pub(super) fn join(&self, path: &str) -> String {
        let start = if path.starts_with(HOLE) { "/" } else { "" };
        let mut whole = format!("{}{start}{path}", self.path);
        while whole.contains("//") {
            whole = whole.replace("//", "/");
        }
        match whole.trim_end_matches('/') {
            "" => "/".to_owned(),
            short => short.to_owned(),
        }
    }

    /// The scope of `scope('/p', …)`, `prefix('Admin', …)` and
    /// `plugin('Shop', …)`.
    pub(super) fn enter(
        &self,
        call: &str,
        name: &str,
        options: Option<&Value>,
        old: bool,
    ) -> Scope {
        let mut inner = self.clone();
        let own = if call == "scope" {
            name.to_owned()
        } else {
            let sign = if old { '_' } else { '-' };
            let given = options.and_then(|list| list.key("path"));
            given.map_or_else(|| format!("/{}", delimited(name, sign)), Value::open)
        };
        if let Some(prefix) = named(options, "prefix") {
            inner.goal.prefix = prefix.as_deref().map(folder);
        }
        if let Some(plugin) = named(options, "plugin") {
            inner.goal.plugin = plugin;
        }
        match call {
            "prefix" => {
                let name = folder(name);
                inner.goal.prefix = Some(match &self.goal.prefix {
                    Some(outer) => format!("{outer}/{name}"),
                    None => name,
                });
            }
            "plugin" => inner.goal.plugin = Some(name.to_owned()),
            _ => {}
        }
        let own = if own.starts_with(HOLE) {
            format!("/{own}")
        } else {
            own
        };
        inner.path = match self.path.as_str() {
            "/" => own,
            outer => format!("{outer}{own}"),
        };
        inner
    }

    /// The code of a target: an array, or `Shop.Admin/Orders::view`.
    pub(super) fn goal(&self, target: Option<&Value>) -> Goal {
        let mut goal = self.goal.clone();
        match target {
            Some(Value::Text(text)) if !text.contains(HOLE) => {
                let (class, action) = text.split_once("::").unwrap_or((text, "index"));
                let (plugin, class) = match class.rsplit_once('.') {
                    Some((plugin, class)) => (Some(plugin), class),
                    None => (None, class),
                };
                let (prefix, name) = match class.rsplit_once('/') {
                    Some((prefix, name)) => (Some(prefix), name),
                    None => (None, class),
                };
                goal.plugin = plugin.map(str::to_owned).or(goal.plugin);
                goal.prefix = prefix.map(folder).or(goal.prefix);
                goal.controller = Some(name.to_owned());
                goal.action = Some(action.to_owned());
            }
            list @ Some(Value::List(_)) => {
                if let Some(plugin) = named(list, "plugin") {
                    goal.plugin = plugin;
                }
                if let Some(prefix) = named(list, "prefix") {
                    goal.prefix = prefix.as_deref().map(folder);
                }
                goal.controller = named(list, "controller").flatten();
                goal.action = named(list, "action").flatten();
            }
            None | Some(Value::Closure(_)) => {}
            Some(_) => goal.open = true,
        }
        goal
    }

    /// A folder of controllers inside the one of the scope.
    pub(super) fn deeper(&self, prefix: &str) -> Option<String> {
        let name = folder(prefix);
        Some(match &self.goal.prefix {
            Some(outer) => format!("{outer}/{name}"),
            None => name,
        })
    }
}
