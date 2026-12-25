use std::collections::{BTreeSet, HashMap};

use ikarita_model::{
    EntryPoint, Interface, NotLookedFor, Page, PartFact, Place, ReaderError, RouteStart,
    StableName, Stop,
};

use crate::apps::Source;
use crate::cake::is_cake;
use crate::child::PhpFiles;
use crate::classes::Classes;
use crate::commands;
use crate::entries::{COMMAND_NOT_FIXED, NOT_ON_MAP, entry};
use crate::jobs::{self, Jobs, Task};
use crate::kinds::{PHP_APP, PHP_FILE};
use crate::parse::{Decl, HOLE};
use crate::parts::name;
use crate::request::{Answer, Folders, Passes, RouteTo, Shows, is_mailer};
use crate::routes::{Drawn, Target, cake, laravel, symfony};
use crate::run::Run;
use crate::views::{self, Shown, Views};

/// Adds each item one time to its part.
struct Items<'p> {
    parts: &'p mut [PartFact],
    at: HashMap<String, usize>,
    seen: BTreeSet<(usize, String)>,
}

impl Items<'_> {
    fn page(&mut self, part: &str, page: Page) {
        if let Some(at) = self.at.get(part).copied()
            && self.seen.insert((at, page.label.clone()))
        {
            self.parts[at].pages.push(page);
        }
    }

    /// A command; `…` for a name that is not a fixed text.
    fn command(&mut self, part: &str, name: Option<String>, pattern: &str, place: Place) {
        self.entry_point(
            part,
            EntryPoint {
                page: None,
                interface: Interface::Cli,
                label: name.unwrap_or_else(|| HOLE.to_string()),
                pattern: pattern.to_owned(),
                place,
            },
        );
    }

    fn entry_point(&mut self, part: &str, point: EntryPoint) {
        if let Some(at) = self.at.get(part).copied()
            && self.seen.insert((at, point.label.clone()))
        {
            self.parts[at].entry_points.push(point);
        }
    }
}

/// The line of a method of a class, else of the class (31e, D576).
fn place_of(files: &PhpFiles, path: &str, class: &str, method: Option<&str>) -> Place {
    let decls = files.code(path).map_or(&[][..], |file| &file.decls);
    let decl = decls
        .iter()
        .find(|decl| decl.name.eq_ignore_ascii_case(class))
        .or_else(|| decls.first());
    let Some(decl) = decl else {
        return Place::file(path);
    };
    let method = method.unwrap_or("__invoke");
    let line = decl
        .methods
        .iter()
        .find(|known| known.name.eq_ignore_ascii_case(method))
        .map_or(decl.line, |known| known.line);
    Place::line(path, line)
}

/// The page that a route shows (33a, "The routes"): the first view inside its
/// method. A view that the method calls wins over the one of its name.
fn page_of(
    files: &PhpFiles,
    path: &str,
    class: &str,
    method: Option<&str>,
    shown: &[Shown],
) -> Option<String> {
    let decls = &files.code(path)?.decls;
    let decl = decls
        .iter()
        .find(|decl| decl.name.eq_ignore_ascii_case(class))
        .or_else(|| decls.first())?;
    let method = method.unwrap_or("__invoke");
    let start = decl
        .methods
        .iter()
        .find(|known| known.name.eq_ignore_ascii_case(method))?
        .line;
    let lines = decls.iter().flat_map(|decl| {
        decl.methods
            .iter()
            .map(|method| method.line)
            .chain([decl.line])
    });
    let end = lines.filter(|line| *line > start).min().unwrap_or(u32::MAX);
    let mut own: Vec<&Shown> = shown
        .iter()
        .filter(|shown| (start..end).contains(&shown.line))
        .collect();
    own.sort_by_key(|shown| (shown.line == start, shown.line));
    own.first().map(|shown| shown.page.label.clone())
}

/// The packages that say what an App is for.
struct Stack {
    laravel: bool,
    cake: bool,
    mcp: bool,
}

impl Stack {
    fn of(run: &Run, at: usize) -> Self {
        let names = |package: &str| run.apps.composer(at).is_some_and(|c| c.names(package));
        let packages = [
            "illuminate/support",
            "illuminate/routing",
            "laravel/framework",
        ];
        Stack {
            laravel: packages.iter().any(|package| names(package)),
            cake: is_cake(&run.apps, at),
            mcp: names("laravel/mcp"),
        }
    }
}

/// What the entry points of a run give.
pub(crate) struct Found {
    pub entries: Vec<NotLookedFor>,
    pub jobs: Jobs,
    pub passes: Passes,
}

/// Adds the routes, the views and the commands of each App to the parts that
/// hold them (31e); gives the entries, and the jobs of the schedules (31f).
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read.
pub(crate) fn add(
    repo: &[String],
    run: &Run,
    kept: &[Vec<&str>],
    files: &mut PhpFiles,
    folders: &[Folders],
    parts: &mut [PartFact],
) -> Result<Found, ReaderError> {
    let mut drawn: Vec<(&str, Drawn)> = Vec::with_capacity(kept.len());
    for (at, mine) in kept.iter().enumerate() {
        let app = &run.apps.list[at];
        let stack = Stack::of(run, at);
        drawn.push(match app.source {
            Source::Laravel => (
                laravel::ROUTE,
                laravel::draw(repo, app, mine, stack.mcp, files)?,
            ),
            Source::Package if stack.laravel => (
                laravel::ROUTE,
                laravel::draw(repo, app, mine, stack.mcp, files)?,
            ),
            Source::Symfony => (symfony::ROUTE, symfony::draw(repo, app, mine, files)?),
            _ if stack.cake => (cake::ROUTE, cake::draw(repo, run, at, mine, files)?),
            // The routes of a bundle, or of the controllers of a package.
            Source::Package => (symfony::ROUTE, symfony::draw(repo, app, mine, files)?),
            _ => ("", Drawn::default()),
        });
    }
    let classes = Classes::new(repo, run, kept, files);
    let mut items = Items {
        at: parts
            .iter()
            .enumerate()
            .map(|(at, part)| (part.name.as_str().to_owned(), at))
            .collect(),
        parts,
        seen: BTreeSet::new(),
    };
    let mut list = BTreeSet::new();
    let mut tasks: Vec<(usize, Task)> = Vec::new();
    let mut names: HashMap<(usize, String), StableName> = HashMap::new();
    let mut passes = Passes::default();
    for (at, (pattern, drawn)) in drawn.into_iter().enumerate() {
        let app = &run.apps.list[at];
        let app_name = name(&PHP_APP, &app.folder)?;
        list.extend(drawn.entries);
        tasks.extend(drawn.tasks.into_iter().map(|task| (at, task)));
        let unit = app.manifest.as_deref().unwrap_or(&app.folder);
        list.extend(drawn.budget.entry(pattern, Place::file(unit)));
        let stack = Stack::of(run, at);
        let mut of_routes: Vec<(Place, String)> = Vec::new();
        let mut of_files: HashMap<&str, Vec<Shown>> = HashMap::new();
        if let Some(kind) = views::kind(app, stack.laravel, stack.cake) {
            let views = Views { repo, app, kind };
            for (view, place) in &drawn.views {
                let Some(page) = views.of_name(view) else {
                    continue;
                };
                // The routes that the file of the routes answers itself.
                let holder = folders[at].holder(&place.path, &app_name);
                of_routes.push((place.clone(), page.label.clone()));
                passes.shows.push(Shows {
                    app: at,
                    from: holder.clone(),
                    place: place.clone(),
                    page: page.place.path.clone(),
                    label: page.label.clone(),
                    mail: false,
                });
                items.page(holder.as_str(), page);
            }
            let pattern = commands::pattern(kind);
            for (text, place) in &drawn.commands {
                let label = commands::name(text);
                let holder = folders[at].holder(&place.path, &app_name);
                if let Some(label) = &label {
                    names.insert((at, label.clone()), holder.clone());
                }
                if label.is_none() {
                    list.insert(entry(COMMAND_NOT_FIXED, Some(place.clone())));
                }
                items.command(holder.as_str(), label, pattern, place.clone());
            }
            let added = commands::added(kept[at].iter().filter_map(|path| files.code(path)));
            for path in &kept[at] {
                let Some(file) = files.code(path) else {
                    continue;
                };
                let (pages, open) = views.of_file(path, file);
                list.extend(open);
                let part = name(&PHP_FILE, path)?;
                let mail = is_mailer(app, files, path);
                for shown in &pages {
                    passes.shows.push(Shows {
                        app: at,
                        from: part.clone(),
                        place: Place::line(path, shown.line),
                        page: shown.page.place.path.clone(),
                        label: shown.page.label.clone(),
                        mail,
                    });
                    items.page(part.as_str(), shown.page.clone());
                }
                of_files.insert(path, pages);
                let mut own: Vec<(&str, String)> = Vec::new();
                for decl in &file.decls {
                    let base = |decl: &Decl| classes.gives_name(files, at, decl);
                    for command in commands::of_class(kind, path, decl, &added, base) {
                        let place = match command.method.as_deref() {
                            Some(method) => place_of(files, path, &decl.name, Some(method)),
                            None => Place::line(path, decl.line),
                        };
                        if command.name.is_none() {
                            list.insert(entry(COMMAND_NOT_FIXED, Some(place.clone())));
                        }
                        if let Some(label) = &command.name {
                            names.insert((at, label.clone()), part.clone());
                            own.push((&decl.name, label.clone()));
                        }
                        items.command(part.as_str(), command.name, pattern, place);
                    }
                }
                let command = |class: &str| {
                    let mut own = own.iter();
                    Some(own.find(|(name, _)| *name == class)?.1.clone())
                };
                let (found, open) = jobs::of_file(path, file, command);
                tasks.extend(found.into_iter().map(|task| (at, task)));
                list.extend(open);
            }
        }
        for route in drawn.routes {
            let label = format!("{} {}", route.method, route.path);
            let declared = route.place.clone();
            let (part, place, page, to) = match &route.target {
                Target::App => {
                    let page = of_routes.iter().find(|(place, _)| *place == route.place);
                    let page = page.map(|(_, label)| label.clone());
                    let to = page.as_ref().and_then(|_| passes.page_at(at, &route.place));
                    let holder = folders[at].holder(&route.place.path, &app_name);
                    (holder, route.place, page, to)
                }
                Target::Unknown => {
                    list.insert(entry(NOT_ON_MAP, Some(route.place)));
                    continue;
                }
                Target::Class(class, method) => {
                    let Some(path) = classes.file(at, class) else {
                        list.insert(entry(NOT_ON_MAP, Some(route.place)));
                        continue;
                    };
                    let method = method.as_deref();
                    let place = place_of(files, &path, class, method);
                    let shown = of_files.get(path.as_str()).map_or(&[][..], Vec::as_slice);
                    let page = page_of(files, &path, class, method, shown);
                    let part = name(&PHP_FILE, &path)?;
                    let to = Stop::member(&path, method.unwrap_or("__invoke"));
                    passes.answers.push(Answer {
                        app: at,
                        label: label.clone(),
                        place: route.place,
                        file: path,
                    });
                    (part, place, page, Some(to))
                }
            };
            passes.routes.push(RouteTo {
                app: at,
                start: RouteStart {
                    owner: part.clone(),
                    label: label.clone(),
                    way_in: declared.path.clone(),
                    through: Vec::new(),
                    place: declared,
                    to: None,
                },
                to,
            });
            items.entry_point(
                part.as_str(),
                EntryPoint {
                    page,
                    interface: Interface::Rest,
                    label,
                    pattern: pattern.to_owned(),
                    place,
                },
            );
        }
    }
    let jobs = jobs::build(run, &classes, &names, folders, tasks)?;
    Ok(Found {
        entries: list.into_iter().collect(),
        jobs,
        passes,
    })
}
