use std::collections::{BTreeSet, HashMap};

use ikarita_model::{EntryPoint, Interface, NotLookedFor, Page, PartFact, Place, ReaderError};

use crate::apps::Source;
use crate::cake::is_cake;
use crate::child::PhpFiles;
use crate::commands;
use crate::entries::{COMMAND_NOT_FIXED, NOT_ON_MAP, entry};
use crate::index::{Declared, Index};
use crate::kinds::{PHP_APP, PHP_FILE};
use crate::lines::{declared, packages};
use crate::parse::{Decl, HOLE};
use crate::parts::name;
use crate::routes::{Drawn, Target, cake, laravel, symfony};
use crate::run::Run;
use crate::views::{self, Views};

/// What finds the file of a class for each App.
struct Classes<'r> {
    repo: &'r [String],
    indexes: Vec<Index<'r>>,
    declared: Vec<Declared>,
    kept: BTreeSet<&'r str>,
}

impl<'r> Classes<'r> {
    fn new(repo: &'r [String], run: &'r Run, kept: &[Vec<&'r str>], files: &PhpFiles) -> Self {
        let deps: Vec<Vec<usize>> = packages(run)
            .iter()
            .map(|list| list.iter().map(|(to, _)| *to).collect())
            .collect();
        Classes {
            repo,
            indexes: (0..kept.len())
                .map(|at| Index::new(run, at, &deps))
                .collect(),
            declared: kept.iter().map(|mine| declared(mine, files)).collect(),
            kept: kept.iter().flatten().copied().collect(),
        }
    }

    /// The kept file of a class.
    fn file(&self, at: usize, class: &str) -> Option<String> {
        self.indexes[at]
            .class(self.repo, &self.declared, class)
            .filter(|path| self.kept.contains(path.as_str()))
    }
}

/// The most base classes above a class that count.
const BASES: usize = 16;

impl Classes<'_> {
    /// True when a base class of the repository gives the name of a command
    /// of CakePHP.
    fn gives_name(&self, files: &PhpFiles, at: usize, decl: &Decl) -> bool {
        let mut base = decl.extends.first().cloned();
        for _ in 0..BASES {
            let Some(class) = base else { return false };
            let file = self.file(at, &class);
            let Some(file) = file.and_then(|path| files.code(&path)) else {
                return false;
            };
            let Some(found) = file.decls.iter().find(|decl| decl.name == class) else {
                return false;
            };
            if found
                .methods
                .iter()
                .any(|method| method.name == "defaultName")
            {
                return true;
            }
            base = found.extends.first().cloned();
        }
        false
    }
}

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

/// Adds the routes of each App to the parts that answer them (31e); gives
/// the entries.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read.
pub(crate) fn add(
    repo: &[String],
    run: &Run,
    kept: &[Vec<&str>],
    files: &mut PhpFiles,
    parts: &mut [PartFact],
) -> Result<Vec<NotLookedFor>, ReaderError> {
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
    for (at, (pattern, drawn)) in drawn.into_iter().enumerate() {
        let app = &run.apps.list[at];
        let app_name = name(&PHP_APP, &app.folder)?;
        list.extend(drawn.entries);
        let unit = app.manifest.as_deref().unwrap_or(&app.folder);
        list.extend(drawn.budget.entry(pattern, Place::file(unit)));
        let stack = Stack::of(run, at);
        if let Some(kind) = views::kind(app, stack.laravel, stack.cake) {
            let views = Views { repo, app, kind };
            for page in drawn.views.iter().filter_map(|view| views.of_name(view)) {
                items.page(app_name.as_str(), page);
            }
            let pattern = commands::pattern(kind);
            for (text, place) in &drawn.commands {
                let label = commands::name(text);
                if label.is_none() {
                    list.insert(entry(COMMAND_NOT_FIXED, Some(place.clone())));
                }
                items.command(app_name.as_str(), label, pattern, place.clone());
            }
            let added = commands::added(kept[at].iter().filter_map(|path| files.code(path)));
            for path in &kept[at] {
                let Some(file) = files.code(path) else {
                    continue;
                };
                let (pages, open) = views.of_file(path, file);
                list.extend(open);
                let part = name(&PHP_FILE, path)?;
                for page in pages {
                    items.page(part.as_str(), page);
                }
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
                        items.command(part.as_str(), command.name, pattern, place);
                    }
                }
            }
        }
        for route in drawn.routes {
            let (part, place) = match &route.target {
                Target::App => (app_name.clone(), route.place),
                Target::Unknown => {
                    list.insert(entry(NOT_ON_MAP, Some(route.place)));
                    continue;
                }
                Target::Class(class, method) => {
                    let Some(path) = classes.file(at, class) else {
                        list.insert(entry(NOT_ON_MAP, Some(route.place)));
                        continue;
                    };
                    let place = place_of(files, &path, class, method.as_deref());
                    (name(&PHP_FILE, &path)?, place)
                }
            };
            items.entry_point(
                part.as_str(),
                EntryPoint {
                    interface: Interface::Rest,
                    label: format!("{} {}", route.method, route.path),
                    pattern: pattern.to_owned(),
                    place,
                },
            );
        }
    }
    Ok(list.into_iter().collect())
}
