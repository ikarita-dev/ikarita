use std::collections::BTreeSet;

use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{Place, ReaderError};

use super::{Drawn, Target, plain_parameters, slashed};
use crate::apps::App;
use crate::child::PhpFiles;
use crate::entries::{IN_CODE_JOBS, NOT_LOADED, PACKAGE_ROUTES, PARTIAL, REFUSED, entry};
use crate::jobs::laravel::{Times, task};
use crate::parse::{Base, Chain, HOLE, Link, Root, Script, Value};
use crate::paths::{at_or_below, file_name, folder_of, in_folder, is_php, is_skipped, join};

mod registrar;
mod resources;
mod scope;

use scope::Scope;

/// The pattern of a route of Laravel (03c).
pub(crate) const ROUTE: &str = "laravel-route";
/// The work on one App.
struct Laravel<'a> {
    repo: &'a [String],
    app: &'a App,
    files: &'a mut PhpFiles,
    rules: Inflections,
    /// The route files that are open now: no loop.
    open: Vec<String>,
    /// Each route file that some code loads.
    loaded: BTreeSet<String>,
    /// True when some code loads a file whose path is not a fixed text.
    dynamic: bool,
    out: Drawn,
}

/// The routes of a Laravel app or of a package for Laravel: `mine` are its
/// kept files, and `mcp` is true when it names `laravel/mcp`.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read.
pub(crate) fn draw(
    repo: &[String],
    app: &App,
    mine: &[&str],
    mcp: bool,
    files: &mut PhpFiles,
) -> Result<Drawn, ReaderError> {
    let mut work = Laravel {
        repo,
        app,
        files,
        rules: Inflections::default(),
        open: Vec::new(),
        loaded: BTreeSet::new(),
        dynamic: false,
        out: Drawn::default(),
    };
    let bootstrap = in_folder(&app.folder, "bootstrap/app.php");
    let providers = mine
        .iter()
        .filter(|path| {
            file_name(path).ends_with("ServiceProvider.php") || path.ends_with("Console/Kernel.php")
        })
        .map(|path| (*path).to_owned());
    for path in std::iter::once(bootstrap).chain(providers) {
        work.file(&path, &Scope::default())?;
    }
    let sources: BTreeSet<String> = std::mem::take(&mut work.loaded);
    work.loaded = sources
        .into_iter()
        .filter(|path| {
            !path.ends_with("ServiceProvider.php")
                && !path.ends_with("Console/Kernel.php")
                && !path.ends_with("bootstrap/app.php")
        })
        .collect();
    let folder = in_folder(&app.folder, "routes");
    let has_routes = |loaded: &BTreeSet<String>| {
        loaded
            .iter()
            .any(|path| at_or_below(&folder, path) && file_name(path) != "console.php")
    };
    if app.source.is_framework() && !has_routes(&work.loaded) && !work.dynamic {
        for (name, prefix) in [("web.php", ""), ("api.php", "api")] {
            let mut scope = Scope::default();
            scope.prefix.push_str(prefix);
            work.file(&in_folder(&folder, name), &scope)?;
        }
    }
    if app.source.is_framework() {
        work.file(&in_folder(&folder, "console.php"), &Scope::default())?;
        // The package `laravel/mcp` loads this file itself, with no prefix.
        if mcp {
            work.file(&in_folder(&folder, "ai.php"), &Scope::default())?;
        }
        work.not_loaded(&folder)?;
    }
    Ok(work.out)
}

impl Laravel<'_> {
    /// The route files that no code loads by a fixed path: when some code
    /// loads a path that is not fixed, their routes have an unknown start;
    /// else only their entry (D651).
    fn not_loaded(&mut self, folder: &str) -> Result<(), ReaderError> {
        let left: Vec<String> = self
            .repo
            .iter()
            .filter(|path| at_or_below(folder, path) && is_php(path))
            .filter(|path| !self.loaded.contains(*path) && file_name(path) != "channels.php")
            .cloned()
            .collect();
        for path in left {
            if self.loaded.contains(&path) {
                continue;
            }
            if self.dynamic {
                let scope = Scope {
                    prefix: HOLE.to_string(),
                    ..Scope::default()
                };
                self.file(&path, &scope)?;
            } else {
                self.entry(NOT_LOADED, Place::file(&path));
            }
        }
        Ok(())
    }

    fn entry(&mut self, text: &str, place: Place) {
        self.out.entries.push(entry(text, Some(place)));
    }

    /// The calls of one file in a scope.
    fn file(&mut self, path: &str, scope: &Scope) -> Result<(), ReaderError> {
        let path = path.to_owned();
        if self.repo.binary_search(&path).is_err() || self.open.contains(&path) {
            return Ok(());
        }
        let first = self.loaded.insert(path.clone());
        let Some(script) = self.files.script(&path)?.cloned() else {
            self.entry(REFUSED, Place::file(&path));
            return Ok(());
        };
        if script.partial && first {
            self.entry(PARTIAL, Place::file(&path));
        }
        self.open.push(path.clone());
        let Script { body, methods, .. } = script;
        self.body(&path, &body, scope)?;
        for (_, body) in &methods {
            self.body(&path, body, scope)?;
        }
        self.open.pop();
        Ok(())
    }

    fn body(&mut self, file: &str, body: &[Value], scope: &Scope) -> Result<(), ReaderError> {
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

    /// The file of a path, or the calls of a closure.
    fn load(&mut self, file: &str, value: &Value, scope: &Scope) -> Result<(), ReaderError> {
        let path = match value {
            Value::Closure(body) => return self.body(file, body, scope),
            Value::List(items) => {
                for item in items {
                    self.load(file, &item.value, scope)?;
                }
                return Ok(());
            }
            Value::Path(_, path) if path.contains(HOLE) => None,
            Value::Path(Root::App, path) => join(&self.app.folder, path),
            Value::Path(Root::Dir(up), path) => {
                let mut folder = folder_of(file);
                for _ in 0..*up {
                    folder = folder_of(folder);
                }
                join(folder, path)
            }
            _ => None,
        };
        match path {
            Some(path) if !is_skipped(&path) => self.file(&path, scope),
            Some(_) => Ok(()),
            None => {
                self.dynamic = true;
                Ok(())
            }
        }
    }

    fn chain(&mut self, file: &str, chain: &Chain, scope: &Scope) -> Result<(), ReaderError> {
        let Some(first) = chain.links.first() else {
            return Ok(());
        };
        let place = Place::line(file, first.line);
        let class = match &chain.base {
            Base::Class(name) => name.rsplit('\\').next().unwrap_or(name),
            Base::Var(name) if name == "router" || name == "route" => "Route",
            Base::Var(name) if name == "schedule" => "Schedule",
            _ => "",
        };
        match class {
            "Route" => return self.registrar(file, &chain.links, scope),
            "Schedule" => return self.schedule(file, &chain.links, &Times::default()),
            "Volt" if first.is("route") => {
                let path = first.arg(0, "uri").map_or(HOLE.to_string(), Value::open);
                let path = scope::joined(&scope.prefix, &path);
                let target = registrar::component(first.arg(1, "componentName"));
                self.add(&["GET".to_owned()], &path, &target, &place);
                return Ok(());
            }
            "Artisan" if first.is("command") => {
                if let Some(name) = first.arg(0, "signature") {
                    self.out.commands.push((name.open(), place));
                }
                // `Artisan::command(…)->daily()` is a schedule too.
                if chain.links.iter().any(|link| link.written.is_some()) {
                    self.schedule(file, &chain.links, &Times::default())?;
                }
                return Ok(());
            }
            "" => {}
            // `Auth::routes()`, `Mcp::web(…)`, `Broadcast::routes()`.
            _ if first.name.to_ascii_lowercase().ends_with("routes")
                || matches!((class, first.name.as_str()), ("Mcp", "web") | ("Folio", _)) =>
            {
                self.entry(PACKAGE_ROUTES, place);
                return Ok(());
            }
            _ => {}
        }
        if let (Base::Free, "require", Some(path)) =
            (&chain.base, first.name.as_str(), first.arg(0, ""))
        {
            return match path {
                Value::Path(..) => self.load(file, path, scope),
                _ => Ok(()),
            };
        }
        for link in &chain.links {
            if link.is("withRouting") {
                self.routing(file, link)?;
            } else if link.is("loadRoutesFrom") {
                if let Some(path) = link.arg(0, "path") {
                    self.load(file, path, scope)?;
                }
            } else {
                // A loop or a helper with routes in its function.
                for arg in &link.args {
                    if let Value::Closure(body) = &arg.value {
                        self.body(file, body, scope)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// `Schedule::command('x')->daily()`; `around` is the time of the groups
    /// around it.
    fn schedule(&mut self, file: &str, links: &[Link], around: &Times) -> Result<(), ReaderError> {
        let mut times = around.clone();
        for link in links {
            times.add(link);
        }
        for link in links {
            if link.is("group") {
                let Some(Value::Closure(body)) = link.args.first().map(|arg| &arg.value) else {
                    return Ok(());
                };
                for value in body {
                    if let Value::Chain(chain) = value {
                        self.schedule(file, &chain.links, &times)?;
                    }
                }
                return Ok(());
            }
            match task(link, &times, Place::line(file, link.line)) {
                Some(Ok(task)) => {
                    self.out.tasks.push(task);
                    return Ok(());
                }
                Some(Err(place)) => {
                    self.entry(IN_CODE_JOBS, place);
                    return Ok(());
                }
                None => {}
            }
        }
        Ok(())
    }

    /// `withRouting(web: …, api: …, apiPrefix: …, then: …, health: '/up')`.
    fn routing(&mut self, file: &str, link: &Link) -> Result<(), ReaderError> {
        let none = Scope::default();
        for (at, name) in [(0, "using"), (1, "web"), (3, "commands"), (8, "then")] {
            if let Some(value) = link.arg(at, name).filter(|value| **value != Value::Other) {
                self.load(file, value, &none)?;
            }
        }
        if let Some(api) = link.arg(2, "api").filter(|value| **value != Value::Other) {
            let prefix = link
                .arg(7, "apiPrefix")
                .map_or_else(|| "api".to_owned(), Value::open);
            let scope = Scope { prefix, ..none };
            self.load(file, api, &scope)?;
        }
        if let Some(path) = link.arg(6, "health").and_then(Value::text) {
            let place = Place::line(file, link.line);
            self.add(&["GET".to_owned()], path, &Target::App, &place);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
