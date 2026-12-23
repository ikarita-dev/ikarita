use ikarita_model::Place;

use super::scope::{Scope, joined};
use super::{Laravel, Target};
use crate::parse::{HOLE, Link, Value};

/// One action: its name, its methods, and the end of its path, where `{}`
/// is the parameter of the resource.
type Action = (&'static str, &'static [&'static str], &'static str);

const RESOURCE: [Action; 7] = [
    ("index", &["GET"], ""),
    ("create", &["GET"], "/create"),
    ("store", &["POST"], ""),
    ("show", &["GET"], "/{}"),
    ("edit", &["GET"], "/{}/edit"),
    ("update", &["PUT", "PATCH"], "/{}"),
    ("destroy", &["DELETE"], "/{}"),
];
const SINGLETON: [Action; 6] = [
    ("create", &["GET"], "/create"),
    ("store", &["POST"], ""),
    ("show", &["GET"], ""),
    ("edit", &["GET"], "/edit"),
    ("update", &["PUT", "PATCH"], ""),
    ("destroy", &["DELETE"], ""),
];

pub(super) fn is_resource(name: &str) -> bool {
    matches!(
        name,
        "resource"
            | "apiResource"
            | "resources"
            | "apiResources"
            | "softDeletableResources"
            | "singleton"
            | "apiSingleton"
            | "singletons"
            | "apiSingletons"
    )
}

/// What the options and the calls after a resource say.
#[derive(Default)]
struct Options {
    api: bool,
    single: bool,
    only: Option<Vec<String>>,
    except: Vec<String>,
    parameters: Vec<(String, String)>,
    shallow: bool,
    creatable: bool,
    destroyable: bool,
}

impl Options {
    fn set(&mut self, name: &str, values: &[&Value]) {
        let texts = || -> Vec<String> {
            let texts = values.iter().flat_map(|value| value.texts());
            texts.map(str::to_owned).collect()
        };
        match name {
            "only" => self.only = Some(texts()),
            "except" => self.except = texts(),
            "parameters" => {
                for item in values.iter().flat_map(|value| value.items()) {
                    if let Some(key) = &item.key {
                        self.parameters.push((key.clone(), item.value.open()));
                    }
                }
            }
            "parameter" => {
                if let [one, other] = values {
                    self.parameters.push((one.open(), other.open()));
                }
            }
            "shallow" => self.shallow = true,
            "creatable" => self.creatable = true,
            "destroyable" => self.destroyable = true,
            _ => {}
        }
    }

    /// True when the resource has this action.
    fn has(&self, action: &str) -> bool {
        let given = match action {
            "create" | "store" if self.single => self.creatable,
            "destroy" if self.single => self.creatable || self.destroyable,
            _ => true,
        };
        let only = self
            .only
            .as_ref()
            .is_none_or(|only| only.iter().any(|name| name == action));
        let form = matches!(action, "create" | "edit");
        given && only && !(self.api && form) && !self.except.iter().any(|name| name == action)
    }
}

impl Laravel<'_> {
    /// `Route::resource('orders', X::class)` and its forms.
    pub(super) fn resource(&mut self, link: &Link, after: &[Link], place: &Place, scope: &Scope) {
        let mut options = Options {
            api: link.name.starts_with("api"),
            single: link.name.to_ascii_lowercase().contains("singleton"),
            ..Options::default()
        };
        let many = link.name.ends_with('s');
        if let Some(list) = link.arg(if many { 1 } else { 2 }, "options") {
            for item in list.items() {
                if let Some(key) = &item.key {
                    options.set(key, &[&item.value]);
                }
            }
        }
        for later in after {
            let values: Vec<&Value> = later.args.iter().map(|arg| &arg.value).collect();
            options.set(&later.name, &values);
        }
        if many {
            for item in link.args.first().map_or(&[][..], |arg| arg.value.items()) {
                let name = item.key.clone().unwrap_or_else(|| HOLE.to_string());
                self.one(&name, Some(&item.value), &options, place, scope);
            }
        } else {
            let name = link.arg(0, "name").map_or(HOLE.to_string(), Value::open);
            self.one(&name, link.arg(1, "controller"), &options, place, scope);
        }
    }

    fn one(
        &mut self,
        name: &str,
        controller: Option<&Value>,
        options: &Options,
        place: &Place,
        scope: &Scope,
    ) {
        let (before, name) = name.rsplit_once('/').unwrap_or(("", name));
        let words: Vec<&str> = name.split('.').collect();
        let last = words.last().copied().unwrap_or_default();
        let nested: String = words[..words.len() - 1]
            .iter()
            .map(|word| format!("{word}/{{{}}}/", self.parameter(word, options)))
            .collect();
        let class = match scope.target(controller) {
            Target::Class(class, _) => Some(class),
            _ => None,
        };
        let actions: &[Action] = if options.single {
            &SINGLETON
        } else {
            &RESOURCE
        };
        for (action, verbs, end) in actions {
            if !options.has(action) {
                continue;
            }
            // The collection keeps its parents, also in a shallow resource.
            let collection = matches!(*action, "index" | "create" | "store")
                || (options.single && *action == "show");
            let parents = if options.shallow && !collection {
                ""
            } else {
                &nested
            };
            let parameter = format!("{{{}}}", self.parameter(last, options));
            let path = format!("{parents}{last}{}", end.replace("{}", &parameter));
            let target = class.as_ref().map_or(Target::Unknown, |class| {
                Target::Class(class.clone(), Some((*action).to_owned()))
            });
            let verbs: Vec<String> = verbs.iter().map(|verb| (*verb).to_owned()).collect();
            let path = joined(&scope.prefix, &joined(before, &path));
            self.add(&verbs, &path, &target, place);
        }
    }

    /// The name of the parameter of a resource: `line-items` gives
    /// `line_item`.
    fn parameter(&self, word: &str, options: &Options) -> String {
        let given = options.parameters.iter().find(|(name, _)| name == word);
        let name = match given {
            Some((_, name)) => name.clone(),
            None => self.rules.singular(word),
        };
        name.replace('-', "_")
    }
}
