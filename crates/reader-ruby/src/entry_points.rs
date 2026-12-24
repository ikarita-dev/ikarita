//! The routes and the views of each Rails app and engine on their parts
//! (27e, "The routes", "The views as pages"; D415, D416). A route is a
//! `rest` entry point of the controller file of the same App, else of
//! the one controller file in a Rails engine of the repository (D451), at
//! the line of `def <action>`, else of its `class`. A `mount` of an engine of the
//! repository is an entry point of the engine App; another `mount` is an
//! entry point of the Rails app at its line.

use std::collections::{BTreeSet, HashMap};

use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{EntryPoint, Interface, NotLookedFor, PartFact, Place, ReaderError};

use crate::child::{Kind, RbFiles, Read};
use crate::entries::{NOT_ON_MAP, PARTIAL, REFUSED, entry};
use crate::index::Index;
use crate::kinds::{RUBY_APP, RUBY_FILE};
use crate::parse::DslFile;
use crate::parts::name;
use crate::paths::{at_or_below, below, in_folder};
use crate::routes::{self, MOUNT, ROUTE};
use crate::run::Run;
use crate::views;
use crate::word::is_rails;

/// What the routes of each App need from the run.
pub(crate) struct Context<'a> {
    pub repo: &'a [String],
    pub run: &'a Run,
    pub kept: &'a BTreeSet<&'a str>,
    pub own: &'a [Index],
    pub rules: &'a [Inflections],
}

/// The file of calls of a path, or the entry of a file that cannot be
/// read.
fn dsl(
    files: &mut RbFiles,
    path: &str,
    list: &mut Vec<NotLookedFor>,
) -> Result<Option<DslFile>, ReaderError> {
    Ok(match files.read(path, Kind::Dsl)? {
        Read::Dsl(file) => {
            if file.partial || file.over {
                list.push(entry(PARTIAL, Some(Place::file(path))));
            }
            Some((**file).clone())
        }
        Read::Refused => {
            list.push(entry(REFUSED, Some(Place::file(path))));
            None
        }
        _ => None,
    })
}

/// The line of an action in a controller file: its `def`, else the
/// `class` of the controller, else none.
fn action_place(files: &RbFiles, path: &str, action: Option<&str>, class: &str) -> Place {
    let Some(file) = files.code(path) else {
        return Place::file(path);
    };
    let def = action.and_then(|action| file.defs.iter().find(|def| def.name == action));
    let line = def.map(|def| def.line).or_else(|| {
        file.decls
            .iter()
            .find(|decl| {
                decl.name.eq_ignore_ascii_case(class) || decl.name.ends_with(&format!("::{class}"))
            })
            .or_else(|| file.decls.first())
            .map(|decl| decl.line)
    });
    line.map_or_else(|| Place::file(path), |line| Place::line(path, line))
}

/// Adds the routes and the pages to the parts; gives the entries.
///
/// # Errors
///
/// An error of the read of a file.
/// The controller of a route of the host in a Rails engine of the
/// repository: the one match of the index of the engines, else none
/// (D451).
fn in_engine<'a>(context: &'a Context<'_>, at: usize, class: &str) -> Option<&'a str> {
    let run = context.run;
    let mut found = (0..run.apps.list.len()).filter_map(|other| {
        let is_engine = other != at && run.words[other].word == "Rails engine";
        let path = context.own[other].exact(class, &[])?;
        let kept =
            context.kept.contains(path) && run.plan.get(path).is_some_and(|code| code.app == other);
        (is_engine && kept).then_some(path)
    });
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

pub(crate) fn add(
    context: &Context<'_>,
    files: &mut RbFiles,
    parts: &mut [PartFact],
) -> Result<Vec<NotLookedFor>, ReaderError> {
    let mut list = Vec::new();
    let at_part: HashMap<String, usize> = parts
        .iter()
        .enumerate()
        .map(|(at, part)| (part.name.as_str().to_owned(), at))
        .collect();
    let mut seen: BTreeSet<(usize, String)> = BTreeSet::new();
    let mut give = |parts: &mut [PartFact], part: &str, point: EntryPoint| {
        if let Some(at) = at_part.get(part).copied()
            && seen.insert((at, point.label.clone()))
        {
            parts[at].entry_points.push(point);
        }
    };
    let run = context.run;
    for (at, app) in run.apps.list.iter().enumerate() {
        if !is_rails(run.words[at].word) {
            continue;
        }
        let mine = |path: &str| {
            context.kept.contains(path) && run.plan.get(path).is_some_and(|code| code.app == at)
        };
        for (owner, page) in views::pages(context.repo, &app.folder, context.kept) {
            if mine(&owner)
                && let Some(index) = at_part.get(name(&RUBY_FILE, &owner)?.as_str())
            {
                parts[*index].pages.push(page);
            }
        }
        let main = in_folder(&app.folder, "config/routes.rb");
        if context.repo.binary_search(&main).is_err() {
            continue;
        }
        let Some(main_file) = dsl(files, &main, &mut list)? else {
            continue;
        };
        let folder = in_folder(&app.folder, "config/routes");
        let mut named = Vec::new();
        for path in context
            .repo
            .iter()
            .filter(|path| at_or_below(&folder, path) && path.ends_with(".rb"))
        {
            if let Some(file) = dsl(files, path, &mut list)? {
                let key = below(&folder, path).trim_end_matches(".rb").to_owned();
                named.push((key, path.clone(), file));
            }
        }
        let rules = &context.rules[at];
        let drawn = routes::draw((&main, &main_file), &named, rules);
        list.extend(drawn.entries);
        let nesting: Vec<String> = drawn.module.into_iter().collect();
        for route in drawn.routes {
            let class = route
                .controller
                .as_ref()
                .map(|controller| format!("{}Controller", rules.camel(controller)));
            let owner = class.as_ref().and_then(|class| {
                context.own[at]
                    .exact(class, &nesting)
                    .filter(|path| mine(path))
                    .or_else(|| in_engine(context, at, class))
                    .map(|path| (path.to_owned(), class.clone()))
            });
            let Some((path, class)) = owner else {
                list.push(entry(NOT_ON_MAP, Some(route.place)));
                continue;
            };
            let place = action_place(files, &path, route.action.as_deref(), &class);
            let point = EntryPoint {
                page: None,
                interface: Interface::Rest,
                label: format!("{} {}", route.method, route.path),
                pattern: ROUTE.to_owned(),
                place,
            };
            give(parts, name(&RUBY_FILE, &path)?.as_str(), point);
        }
        for mount in drawn.mounts {
            let engine = mount.target.as_deref().and_then(|target| {
                run.apps
                    .list
                    .iter()
                    .enumerate()
                    .find_map(|(other, engine)| {
                        let is_engine = other != at && run.words[other].word == "Rails engine";
                        let file = context.own[other].exact(target, &[])?;
                        is_engine.then(|| (engine.folder.clone(), file.to_owned()))
                    })
            });
            let label = format!("ANY {}", mount.path);
            let (part, place) = match engine {
                Some((folder, file)) => {
                    let line = files
                        .code(&file)
                        .and_then(|code| {
                            code.decls.iter().find(|decl| {
                                mount
                                    .target
                                    .as_deref()
                                    .is_some_and(|t| t.trim_start_matches("::") == decl.name)
                            })
                        })
                        .map(|decl| decl.line);
                    let place =
                        line.map_or_else(|| Place::file(&file), |line| Place::line(&file, line));
                    (name(&RUBY_APP, &folder)?, place)
                }
                None => (name(&RUBY_APP, &app.folder)?, mount.place),
            };
            let point = EntryPoint {
                page: None,
                interface: Interface::Rest,
                label,
                pattern: MOUNT.to_owned(),
                place,
            };
            give(parts, part.as_str(), point);
        }
    }
    Ok(list)
}
