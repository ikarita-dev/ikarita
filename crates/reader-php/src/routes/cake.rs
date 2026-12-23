use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{Place, ReaderError};

use super::{Drawn, Target, methods};
use crate::cake::{is_cake, namespace};
use crate::child::PhpFiles;
use crate::entries::{PARTIAL, REFUSED, entry};
use crate::parse::{Base, Chain, HOLE, Link, Script, Value};
use crate::paths::{at_or_below, below, file_name, in_folder, is_skipped};
use crate::run::Run;

mod controllers;
mod resources;
mod scope;

use controllers::Controller;
pub(crate) use controllers::{actions, controller};
use scope::{Class, Goal, Scope};

/// The pattern of a route of CakePHP (03c).
pub(crate) const ROUTE: &str = "cakephp-route";
const VERBS: [&str; 7] = ["get", "post", "put", "patch", "delete", "options", "head"];

/// The work on one App.
struct Cake<'a> {
    files: &'a mut PhpFiles,
    /// The namespace of `src/`.
    space: String,
    /// The controllers of the kept files, for the fallbacks.
    controllers: Vec<Controller>,
    rules: Inflections,
    /// True before CakePHP 4: other words for the paths.
    old: bool,
    class: Class,
    out: Drawn,
}

/// The routes of a CakePHP app or plugin: `mine` are its kept files.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read.
pub(crate) fn draw(
    repo: &[String],
    run: &Run,
    at: usize,
    mine: &[&str],
    files: &mut PhpFiles,
) -> Result<Drawn, ReaderError> {
    if !is_cake(&run.apps, at) {
        return Ok(Drawn::default());
    }
    let app = &run.apps.list[at];
    let version = run.apps.composer(at).and_then(|composer| {
        let mut required = composer.require.iter();
        let cake = required.find(|required| required.name == "cakephp/cakephp")?;
        cake.version.as_deref()?.chars().find(char::is_ascii_digit)
    });
    let mut work = Cake {
        space: namespace(&run.apps, at, app).unwrap_or_else(|| "App".to_owned()),
        controllers: controllers::find(mine, files),
        files,
        rules: Inflections::default(),
        old: matches!(version, Some('2' | '3')),
        class: Class::Plain,
        out: Drawn::default(),
    };
    // The routes of the app, then those of each plugin inside it.
    let main = in_folder(&app.folder, "config/routes.php");
    let plugins = in_folder(&app.folder, "plugins");
    let of_plugin = |path: &&String| {
        at_or_below(&plugins, path)
            && below(&plugins, path).ends_with("config/routes.php")
            && !is_skipped(path)
            && run.apps.owner(path) == Some(at)
    };
    let mut list = vec![main];
    list.extend(repo.iter().filter(of_plugin).cloned());
    list.extend(mine.iter().filter_map(|path| {
        let name = file_name(path);
        let holds = name.ends_with("Plugin.php") || name == "Application.php";
        holds.then(|| (*path).to_owned())
    }));
    for path in list {
        if repo.binary_search(&path).is_ok() {
            work.file(&path)?;
        }
    }
    Ok(work.out)
}

impl Cake<'_> {
    fn file(&mut self, path: &String) -> Result<(), ReaderError> {
        let Some(script) = self.files.script(path)?.cloned() else {
            let refused = entry(REFUSED, Some(Place::file(path)));
            self.out.entries.push(refused);
            return Ok(());
        };
        let Script {
            body,
            methods,
            partial,
        } = script;
        if partial && methods.is_empty() {
            let part = entry(PARTIAL, Some(Place::file(path)));
            self.out.entries.push(part);
        }
        let mut scope = Scope::new(self.class);
        self.body(path, &body, &mut scope);
        for (name, body) in &methods {
            if name == "routes" {
                self.body(path, body, &mut Scope::new(self.class));
            }
        }
        Ok(())
    }

    fn body(&mut self, file: &str, body: &[Value], scope: &mut Scope) {
        for value in body {
            if !self.out.budget.steps(1) {
                return;
            }
            match value {
                Value::Chain(chain) => self.chain(file, chain, scope),
                Value::Closure(inner) => self.body(file, inner, scope),
                _ => {}
            }
        }
    }

    fn chain(&mut self, file: &str, chain: &Chain, scope: &mut Scope) {
        let builder = match &chain.base {
            Base::Var(_) => true,
            Base::Class(name) => name.rsplit('\\').next() == Some("Router"),
            _ => false,
        };
        for (at, link) in chain.links.iter().enumerate() {
            if builder && self.link(file, link, &chain.links[at + 1..], scope) {
                continue;
            }
            for arg in &link.args {
                if let Value::Closure(body) = &arg.value {
                    self.body(file, body, &mut scope.clone());
                }
            }
        }
    }

    /// One call of the route builder; false for a call that it does not
    /// know.
    fn link(&mut self, file: &str, link: &Link, after: &[Link], scope: &mut Scope) -> bool {
        let place = Place::line(file, link.line);
        let first = || link.arg(0, "name").map_or(HOLE.to_string(), Value::open);
        let options = link.args.get(1).map(|arg| &arg.value);
        let body = link.args.iter().find_map(|arg| arg.value.closure());
        match link.name.as_str() {
            "defaultRouteClass" => {
                self.class = Class::of(link.args.first().map(|arg| &arg.value));
                scope.class = self.class;
            }
            "setRouteClass" => scope.class = Class::of(link.args.first().map(|arg| &arg.value)),
            "scope" | "plugin" | "prefix" => {
                let mut inner = scope.enter(&link.name, &first(), options, self.old);
                self.body(file, body.unwrap_or_default(), &mut inner);
            }
            "resources" => {
                let mut inner = self.resources(&first(), options, &place, scope);
                self.body(file, body.unwrap_or_default(), &mut inner);
            }
            "fallbacks" => {
                let mut inner = scope.clone();
                if let Some(class) = link.args.first() {
                    inner.class = Class::of(Some(&class.value));
                }
                let any = methods(None);
                let index = Goal {
                    action: Some("index".to_owned()),
                    ..inner.goal(None)
                };
                self.connect("/{controller}", &index, &any, &place, &inner);
                let each = inner.goal(None);
                self.connect("/{controller}/{action}/*", &each, &any, &place, &inner);
            }
            "redirect" => {}
            verb if verb == "connect" || VERBS.contains(&verb) => {
                let goal = scope.goal(options);
                let set = after
                    .iter()
                    .take_while(|next| next.name != "connect")
                    .find(|next| next.is("setMethods"))
                    .and_then(|next| next.args.first())
                    .map(|arg| &arg.value);
                let list = if verb == "connect" {
                    methods(set.or_else(|| options.and_then(|list| list.key("_method"))))
                } else {
                    vec![verb.to_ascii_uppercase()]
                };
                self.connect(&first(), &goal, &list, &place, scope);
            }
            _ => return false,
        }
        true
    }

    /// One route; a route with `{controller}` or `{action}` is one for each
    /// controller and each action of its scope.
    fn connect(&mut self, path: &str, goal: &Goal, list: &[String], place: &Place, scope: &Scope) {
        let whole = scope.join(path);
        let space = match &goal.plugin {
            Some(plugin) => plugin.replace('/', "\\"),
            None => self.space.clone(),
        };
        let mut folder = format!("{space}\\Controller\\");
        if let Some(prefix) = &goal.prefix {
            folder.push_str(&prefix.replace('/', "\\"));
            folder.push('\\');
        }
        let holes = |name: &str| {
            [format!("{{{name}}}"), format!(":{name}")]
                .into_iter()
                .find(|hole| whole.contains(hole.as_str()))
        };
        let (controller, action) = (holes("controller"), holes("action"));
        if controller.is_none() && action.is_none() {
            let target = match &goal.controller {
                Some(name) => {
                    let action = goal.action.clone().unwrap_or_else(|| "index".to_owned());
                    Target::Class(format!("{folder}{name}Controller"), Some(action))
                }
                None => Target::Unknown,
            };
            self.out.route(list, &whole, &target, place);
            return;
        }
        let found: Vec<Controller> = self
            .controllers
            .iter()
            .filter(|known| known.folder == folder)
            .filter(|known| {
                goal.controller
                    .as_ref()
                    .is_none_or(|name| *name == known.name)
            })
            .cloned()
            .collect();
        for known in found {
            let mut path = whole.clone();
            if let Some(hole) = &controller {
                path = path.replace(hole.as_str(), &scope.class.controller(&known.name));
            }
            let class = format!("{folder}{}Controller", known.name);
            let Some(hole) = &action else {
                let name = goal.action.clone().unwrap_or_else(|| "index".to_owned());
                if known.actions.contains(&name) {
                    let target = Target::Class(class, Some(name));
                    self.out.route(list, &path, &target, place);
                }
                continue;
            };
            for name in &known.actions {
                // `/orders/index` is `/orders` too.
                if name == "index" && controller.is_some() {
                    continue;
                }
                let path = path.replace(hole.as_str(), &scope.class.action(name));
                let target = Target::Class(class.clone(), Some(name.clone()));
                self.out.route(list, &path, &target, place);
            }
        }
    }
}

#[cfg(test)]
mod tests;
