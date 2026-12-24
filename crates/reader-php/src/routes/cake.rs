use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{Place, ReaderError};

use super::{Drawn, methods};
use crate::cake::{is_cake, namespace};
use crate::child::PhpFiles;
use crate::entries::{DYNAMIC, NOT_HELD, PARTIAL, REFUSED, entry};
use crate::parse::{Base, Chain, HOLE, Link, Root, Script, Value};
use crate::paths::{at_or_below, below, file_name, in_folder, is_skipped};
use crate::run::Run;

mod connect;
mod controllers;
mod expand;
mod limits;
mod resources;
mod scope;
mod template;

use connect::{Call, Connected};
use controllers::Controller;
pub(crate) use controllers::{actions, controller};
use limits::Limits;
use scope::{Class, Goal, Scope};

/// The pattern of a route of CakePHP (03c).
pub(crate) const ROUTE: &str = "cakephp-route";
const VERBS: [&str; 7] = ["get", "post", "put", "patch", "delete", "options", "head"];

/// The work on one App.
struct Cake<'a> {
    repo: &'a [String],
    files: &'a mut PhpFiles,
    /// The namespace of `src/`.
    space: String,
    /// The controllers of the kept files, for the fallbacks.
    controllers: Vec<Controller>,
    rules: Inflections,
    /// True before CakePHP 4: other words for the paths.
    old: bool,
    /// True before CakePHP 5: `:id` is a key as `{id}`.
    colons: bool,
    class: Class,
    list: Vec<Connected>,
    /// The files that are open now, for a file that includes itself.
    open: Vec<String>,
    /// The branches of the open file.
    branches: Vec<(u32, u32)>,
    main: bool,
    maybe: bool,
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
        repo,
        space: namespace(&run.apps, at, app).unwrap_or_else(|| "App".to_owned()),
        controllers: controllers::find(mine, files),
        files,
        rules: Inflections::default(),
        old: matches!(version, Some('2' | '3')),
        colons: !version.is_some_and(|version| version >= '5'),
        class: Class::Plain,
        list: Vec::new(),
        open: Vec::new(),
        branches: Vec::new(),
        main: true,
        maybe: false,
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
            let mut scope = Scope::new(work.class);
            work.file(&path, &mut scope)?;
        }
        work.main = false;
    }
    Ok(work.finish())
}

impl Cake<'_> {
    fn file(&mut self, path: &String, scope: &mut Scope) -> Result<(), ReaderError> {
        let Some(script) = self.files.script(path)?.cloned() else {
            let refused = entry(REFUSED, Some(Place::file(path)));
            self.out.entries.push(refused);
            return Ok(());
        };
        let Script {
            body,
            methods,
            branches,
            partial,
        } = script;
        if partial && methods.is_empty() {
            let part = entry(PARTIAL, Some(Place::file(path)));
            self.out.entries.push(part);
        }
        let around = std::mem::replace(&mut self.branches, branches);
        self.open.push(path.clone());
        self.body(path, &body, scope)?;
        for (name, body) in &methods {
            if name == "routes" {
                self.body(path, body, &mut Scope::new(self.class))?;
            }
        }
        self.open.pop();
        self.branches = around;
        Ok(())
    }

    fn body(&mut self, file: &str, body: &[Value], scope: &mut Scope) -> Result<(), ReaderError> {
        for value in body {
            if !self.out.budget.steps(1) {
                return Ok(());
            }
            match value {
                Value::Chain(chain) => self.chain(file, chain, scope)?,
                Value::Closure(inner) => self.body(file, inner, scope)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn chain(&mut self, file: &str, chain: &Chain, scope: &mut Scope) -> Result<(), ReaderError> {
        if let (Base::Free, [link]) = (&chain.base, chain.links.as_slice())
            && link.name == "require"
        {
            return self.include(file, link, scope);
        }
        let builder = match &chain.base {
            Base::Var(_) => true,
            Base::Class(name) => name.rsplit('\\').next() == Some("Router"),
            _ => false,
        };
        for (at, link) in chain.links.iter().enumerate() {
            if builder && self.link(file, link, &chain.links[at + 1..], scope)? {
                continue;
            }
            for arg in &link.args {
                if let Value::Closure(body) = &arg.value {
                    self.body(file, body, &mut scope.clone())?;
                }
            }
        }
        Ok(())
    }

    /// One call of the route builder; false for a call that it does not
    /// know.
    fn link(
        &mut self,
        file: &str,
        link: &Link,
        after: &[Link],
        scope: &mut Scope,
    ) -> Result<bool, ReaderError> {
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
                self.body(file, body.unwrap_or_default(), &mut inner)?;
            }
            "resources" => {
                let mut inner = self.resources(&first(), options, &place, scope);
                self.body(file, body.unwrap_or_default(), &mut inner)?;
            }
            "fallbacks" => {
                let mut inner = scope.clone();
                if let Some(class) = link.args.first() {
                    inner.class = Class::of(Some(&class.value));
                }
                let call = || Call {
                    place: &place,
                    scope: &inner,
                    limits: Limits::default(),
                    class: None,
                };
                let index = Goal {
                    action: Some("index".to_owned()),
                    ..inner.goal(None)
                };
                self.connect("/{controller}", index, methods(None), call());
                let each = inner.goal(None);
                self.connect("/{controller}/{action}/*", each, methods(None), call());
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
                // The third argument of `get` is a name.
                let more = (verb == "connect")
                    .then(|| link.arg(2, "options"))
                    .flatten();
                let class = more.and_then(|more| more.key("routeClass"));
                let call = Call {
                    place: &place,
                    scope,
                    limits: Limits::of(more, after),
                    class: class.map(|class| Class::of(Some(class))),
                };
                self.connect(&first(), goal, list, call);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// `require __DIR__ . '/routes/api.php'` in a file of routes: its code
    /// runs in the same scope.
    fn include(&mut self, file: &str, link: &Link, scope: &mut Scope) -> Result<(), ReaderError> {
        let place = Place::line(file, link.line);
        let path = match link.args.first().map(|arg| &arg.value) {
            Some(Value::Path(Root::Dir(up), rest)) => {
                let mut folder = file;
                for _ in 0..=*up {
                    folder = folder.rsplit_once('/').map_or("", |(before, _)| before);
                }
                Some(in_folder(folder, rest.trim_start_matches('/')))
            }
            // `CONFIG . 'routes/api.php'`: the folder of `config/routes.php`.
            Some(Value::Text(text)) => text
                .strip_prefix(HOLE)
                .filter(|rest| !rest.contains(HOLE) && !rest.is_empty())
                .and_then(|rest| {
                    let folder = file.rfind("config/").map(|at| &file[..at + 6])?;
                    Some(in_folder(folder, rest.trim_start_matches('/')))
                }),
            _ => None,
        };
        let Some(path) = path else {
            self.out.entries.push(entry(DYNAMIC, Some(place)));
            return Ok(());
        };
        if self.repo.binary_search(&path).is_err() {
            self.out.entries.push(entry(NOT_HELD, Some(place)));
            return Ok(());
        }
        if self.open.contains(&path) {
            return Ok(());
        }
        let around = |(first, last): &(u32, u32)| (*first..=*last).contains(&link.line);
        let maybe = self.maybe;
        self.maybe |= self.branches.iter().any(around);
        let done = self.file(&path, scope);
        self.maybe = maybe;
        done
    }
}

#[cfg(test)]
mod tests;
