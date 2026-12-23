use ikarita_jsonc::yaml::{self, Entry};
use ikarita_model::{Place, ReaderError};

use super::{One, Symfony};
use crate::entries::PACKAGE_ROUTES;
use crate::parse::{Base, Chain, HOLE, Link, Script, Value};

/// The texts of a prefix or of a path: one, or one for each locale.
fn texts(value: &yaml::Value) -> Vec<String> {
    match value {
        yaml::Value::Text(text) => vec![text.clone()],
        yaml::Value::Map(list) => list.iter().flat_map(|entry| texts(&entry.value)).collect(),
        _ => vec![HOLE.to_string()],
    }
}

/// The same for a value of PHP.
pub(super) fn paths(value: Option<&Value>) -> Vec<String> {
    match value {
        None => vec![String::new()],
        Some(Value::List(items)) => items.iter().map(|item| item.value.open()).collect(),
        Some(value) => vec![value.open()],
    }
}

fn get<'a>(map: &'a [Entry], name: &str) -> Option<&'a yaml::Value> {
    map.iter()
        .find(|entry| entry.key == name)
        .map(|entry| &entry.value)
}

/// The value of PHP for a text or a list of YAML.
fn value(from: &yaml::Value) -> Value {
    match from {
        yaml::Value::Text(text) => Value::Text(text.clone()),
        yaml::Value::List(list) => Value::list_of(list),
        yaml::Value::Map(_) | yaml::Value::Other => Value::Other,
    }
}

/// Each prefix before each other one: `/{_locale}` and `/admin`.
fn nested(outer: &[String], inner: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    for one in outer {
        for other in inner {
            let (one, other) = (one.trim_matches('/'), other.trim().trim_matches('/'));
            let sign = if one.is_empty() || other.is_empty() {
                ""
            } else {
                "/"
            };
            found.push(format!("{one}{sign}{other}"));
        }
    }
    found
}

/// The array of `Routes::config([…])` as the mapping of a YAML file.
fn mapping(list: &Value) -> Vec<Entry> {
    list.items()
        .iter()
        .filter_map(|item| {
            let value = match &item.value {
                Value::Class(name) => yaml::Value::Text(name.clone()),
                Value::Path(_, _) | Value::Closure(_) | Value::Chain(_) | Value::Other => {
                    yaml::Value::Other
                }
                Value::Text(text) => yaml::Value::Text(text.clone()),
                list @ Value::List(items) => {
                    if items.iter().any(|item| item.key.is_some()) {
                        yaml::Value::Map(mapping(list))
                    } else if let [class, method] = items.as_slice()
                        && let (Value::Class(class), Some(method)) =
                            (&class.value, method.value.text())
                    {
                        yaml::Value::Text(format!("{class}::{method}"))
                    } else {
                        yaml::Value::List(items.iter().map(|i| i.value.open()).collect())
                    }
                }
            };
            Some(Entry {
                key: item.key.clone()?,
                line: item.line,
                value,
            })
        })
        .collect()
}

impl Symfony<'_> {
    /// The items of a route file: a route with a `path`, or a `resource`.
    pub(super) fn items(
        &mut self,
        file: &str,
        top: &[Entry],
        prefixes: &[String],
    ) -> Result<(), ReaderError> {
        for item in top {
            let yaml::Value::Map(map) = &item.value else {
                continue;
            };
            let place = Place::line(file, item.line);
            if item.key.starts_with("when@") {
                // The routes of the tools of a developer are not of the app.
                let before = self.out.entries.len();
                self.items(file, map, prefixes)?;
                let mut at = 0;
                self.out.entries.retain(|entry| {
                    at += 1;
                    at <= before || entry.text != PACKAGE_ROUTES
                });
            } else if let Some(resource) = get(map, "resource") {
                let resource = match resource {
                    yaml::Value::Map(inner) => get(inner, "path").map_or(Value::Other, value),
                    other => value(other),
                };
                let inner = get(map, "prefix").map_or(vec![String::new()], texts);
                self.load(file, &resource, nested(prefixes, &inner), place)?;
            } else if let Some(path) = get(map, "path") {
                let defaults = match get(map, "defaults") {
                    Some(yaml::Value::Map(defaults)) => defaults.as_slice(),
                    _ => &[],
                };
                let methods = get(map, "methods").map(value);
                for path in texts(path) {
                    let one = One {
                        path,
                        methods: methods.as_ref(),
                        controller: yaml::text(map, "controller")
                            .or_else(|| yaml::text(defaults, "_controller")),
                        template: yaml::text(map, "template")
                            .or_else(|| yaml::text(defaults, "template")),
                        place: place.clone(),
                    };
                    self.one(&one, prefixes);
                }
            }
        }
        Ok(())
    }

    /// A route file in PHP: an array, a function that gets the configurator,
    /// or `configureRoutes` of the kernel.
    pub(super) fn script(
        &mut self,
        file: &str,
        script: &Script,
        prefixes: &[String],
    ) -> Result<(), ReaderError> {
        for value in &script.body {
            match value {
                Value::List(_) => self.items(file, &mapping(value), prefixes)?,
                Value::Closure(body) => self.calls(file, body, prefixes)?,
                Value::Chain(chain) => {
                    let list = chain
                        .links
                        .first()
                        .filter(|link| link.is("config"))
                        .and_then(|link| link.args.first());
                    if let Some(list) = list {
                        self.items(file, &mapping(&list.value), prefixes)?;
                    }
                }
                _ => {}
            }
        }
        for (name, body) in &script.methods {
            if name == "configureRoutes" {
                self.calls(file, body, prefixes)?;
            }
        }
        Ok(())
    }

    fn calls(
        &mut self,
        file: &str,
        body: &[Value],
        prefixes: &[String],
    ) -> Result<(), ReaderError> {
        for value in body {
            if let Value::Chain(
                chain @ Chain {
                    base: Base::Var(_), ..
                },
            ) = value
            {
                self.configurator(file, &chain.links, prefixes)?;
            }
        }
        Ok(())
    }

    /// `$routes->import('../src/Controller/', 'attribute')->prefix('/x')` and
    /// `$routes->add('n', '/p')->controller([X::class, 'm'])->add(…)`.
    fn configurator(
        &mut self,
        file: &str,
        links: &[Link],
        prefixes: &[String],
    ) -> Result<(), ReaderError> {
        let mut around = prefixes.to_vec();
        for (at, link) in links.iter().enumerate() {
            let own = || links[at + 1..].iter().take_while(|next| !next.is("add"));
            let find = |name: &str| {
                own()
                    .find(|next| next.is(name))
                    .and_then(|next| next.args.first())
                    .map(|arg| &arg.value)
            };
            let place = Place::line(file, link.line);
            match link.name.as_str() {
                "import" => {
                    let resource = link.arg(0, "resource").cloned().unwrap_or(Value::Other);
                    let resource = resource.key("path").cloned().unwrap_or(resource);
                    let inner = paths(find("prefix"));
                    return self.load(file, &resource, nested(prefixes, &inner), place);
                }
                "prefix" => {
                    let inner = paths(link.args.first().map(|arg| &arg.value));
                    around = nested(prefixes, &inner);
                }
                "add" => {
                    let controller = find("controller").and_then(|value| match value {
                        Value::Class(name) => Some(name.clone()),
                        Value::Text(text) => Some(text.clone()),
                        Value::List(items) => match items.as_slice() {
                            [class, method] => {
                                let Value::Class(name) = &class.value else {
                                    return None;
                                };
                                Some(format!("{name}::{}", method.value.open()))
                            }
                            _ => None,
                        },
                        _ => None,
                    });
                    for path in paths(link.arg(1, "path")) {
                        let one = One {
                            path,
                            methods: find("methods"),
                            controller: Some(controller.as_deref().unwrap_or("…")),
                            template: None,
                            place: place.clone(),
                        };
                        self.one(&one, &around);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
