use std::collections::{BTreeSet, HashMap};

use ikarita_model::{EntryPoint, Interface, NotLookedFor, PartFact, Place, ReaderError};

use crate::apps::Source;
use crate::cake::is_cake;
use crate::child::PhpFiles;
use crate::entries::{NOT_ON_MAP, entry};
use crate::index::{Declared, Index};
use crate::kinds::{PHP_APP, PHP_FILE};
use crate::lines::{declared, packages};
use crate::parts::name;
use crate::routes::{Drawn, Target, cake, laravel, symfony};
use crate::run::Run;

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

/// Adds each item one time to its part.
struct Items<'p> {
    parts: &'p mut [PartFact],
    at: HashMap<String, usize>,
    seen: BTreeSet<(usize, String)>,
}

impl Items<'_> {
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
        let names = |package: &str| run.apps.composer(at).is_some_and(|c| c.names(package));
        let mcp = names("laravel/mcp");
        let for_laravel = names("illuminate/support")
            || names("laravel/framework")
            || names("illuminate/routing");
        drawn.push(match app.source {
            Source::Laravel => (laravel::ROUTE, laravel::draw(repo, app, mine, mcp, files)?),
            Source::Package if for_laravel => {
                (laravel::ROUTE, laravel::draw(repo, app, mine, mcp, files)?)
            }
            Source::Symfony => (symfony::ROUTE, symfony::draw(repo, app, mine, files)?),
            _ if is_cake(&run.apps, at) => (cake::ROUTE, cake::draw(repo, run, at, mine, files)?),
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
