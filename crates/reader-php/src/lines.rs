use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{FactKind, NotLookedFor, Place, ReaderError, UsesFact, UsesTarget};

use crate::apps::{App, Source};
use crate::cake;
use crate::child::PhpFiles;
use crate::entries::{DYNAMIC, NOT_HELD, entry};
use crate::index::{Declared, Index};
use crate::kinds::{PHP_APP, PHP_FILE};
use crate::parse::{ClassRef, PhpFile};
use crate::parts::name;
use crate::paths::below;
use crate::run::Run;

/// The lines between the parts, and what goes with them.
#[derive(Default)]
pub(crate) struct Lines {
    pub uses: Vec<UsesFact>,
    /// The base classes of the app that each file extends, with no line
    /// (31c, D571).
    pub bases: BTreeMap<String, BTreeSet<String>>,
    pub entries: Vec<NotLookedFor>,
}

/// The lowest line of each relation of one fact, with the name of its item.
type Lowest = BTreeMap<(String, String, FactKind), (u32, Option<String>)>;

fn add(lowest: &mut Lowest, fact: FactKind, from: &str, to: &str, line: u32, name: Option<String>) {
    if from == to {
        return;
    }
    let item = lowest
        .entry((from.to_owned(), to.to_owned(), fact))
        .or_insert_with(|| (line, name.clone()));
    if line < item.0 {
        *item = (line, name);
    }
}

/// The packages of the repository that each App names in `require`: the Apps
/// and the line of the name.
pub(crate) fn packages(run: &Run) -> Vec<Vec<(usize, u32)>> {
    let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
    for at in 0..run.apps.list.len() {
        if let Some(name) = run.apps.composer(at).and_then(|c| c.name.as_deref()) {
            by_name.entry(name).or_default().push(at);
        }
    }
    (0..run.apps.list.len())
        .map(|at| {
            let require = run
                .apps
                .composer(at)
                .map_or(&[][..], |composer| &composer.require);
            require
                .iter()
                .filter_map(
                    |required| match by_name.get(required.name.as_str())?.as_slice() {
                        [to] if *to != at => Some((*to, required.line)),
                        _ => None,
                    },
                )
                .collect()
        })
        .collect()
}

/// The lines of the kept files (31c). `kept` holds the kept files of each
/// App.
pub(crate) fn lines(
    repo: &[String],
    run: &Run,
    kept: &[Vec<&str>],
    files: &PhpFiles,
) -> Result<Lines, ReaderError> {
    let packages = packages(run);
    let deps: Vec<Vec<usize>> = packages
        .iter()
        .map(|list| list.iter().map(|(to, _)| *to).collect())
        .collect();
    let declared: Vec<Declared> = kept.iter().map(|mine| declared(mine, files)).collect();
    let on_map: BTreeSet<&str> = kept.iter().flatten().copied().collect();
    let mut lines = Lines::default();
    let mut lowest = Lowest::new();
    for (at, mine) in kept.iter().enumerate() {
        let index = Index::new(run, at, &deps);
        let app = &run.apps.list[at];
        for path in mine {
            let Some(file) = files.code(path) else {
                continue;
            };
            if let Some(line) = file.dynamic {
                lines
                    .entries
                    .push(entry(DYNAMIC, Some(Place::line(path, line))));
            }
            for class in &file.classes {
                let real_time = class
                    .name
                    .strip_prefix("Facades\\")
                    .filter(|_| app.source == Source::Laravel);
                let written = real_time.unwrap_or(&class.name);
                let Some(to) = index.class(repo, &declared, written) else {
                    continue;
                };
                if !on_map.contains(to.as_str()) {
                    continue;
                }
                if is_base(app, &to) && only_extends(file, class) {
                    lines
                        .bases
                        .entry((*path).to_owned())
                        .or_default()
                        .insert(short(written).to_owned());
                    continue;
                }
                let found = Some(written.to_owned());
                add(
                    &mut lowest,
                    FactKind::ClassName,
                    path,
                    &to,
                    class.line,
                    found,
                );
            }
            for word in &file.conventions {
                if let Some(class) = cake::class_of(&run.apps, at, file, word)
                    && let Some(to) = index.class(repo, &declared, &class)
                    && on_map.contains(to.as_str())
                {
                    let found = Some(word.written.clone());
                    add(&mut lowest, FactKind::Constant, path, &to, word.line, found);
                }
            }
            for call in &file.calls {
                if let Some(to) = index.function(&declared, &call.names)
                    && on_map.contains(to.as_str())
                {
                    let found = Some(format!("function {}", short(&call.written)));
                    add(&mut lowest, FactKind::Constant, path, &to, call.line, found);
                }
            }
        }
    }
    for reached in &run.requires {
        if !on_map.contains(reached.from.as_str()) {
            continue;
        }
        let from = reached.from.as_str();
        match &reached.to {
            Some((to, exact)) if on_map.contains(to.as_str()) => {
                let (fact, found) = if *exact {
                    (FactKind::Import, None)
                } else {
                    let found = format!("require {}", reached.written);
                    (FactKind::Constant, Some(found))
                };
                add(&mut lowest, fact, from, to, reached.line, found);
            }
            Some(_) => {}
            None => lines
                .entries
                .push(entry(NOT_HELD, Some(Place::line(from, reached.line)))),
        }
    }
    for ((from, to, fact), (line, found)) in lowest {
        lines.uses.push(UsesFact {
            from: name(&PHP_FILE, &from)?,
            target: UsesTarget::Part(name(&PHP_FILE, &to)?),
            fact,
            name: found,
            place: Place::line(&from, line),
        });
    }
    for (at, list) in packages.iter().enumerate() {
        let Some(manifest) = &run.apps.list[at].manifest else {
            continue;
        };
        for (to, line) in list {
            lines.uses.push(UsesFact {
                from: name(&PHP_APP, &run.apps.list[at].folder)?,
                target: UsesTarget::Part(name(&PHP_APP, &run.apps.list[*to].folder)?),
                fact: FactKind::PackageDependency,
                name: None,
                place: Place::line(manifest, *line),
            });
        }
    }
    Ok(lines)
}

pub(crate) fn declared(mine: &[&str], files: &PhpFiles) -> Declared {
    let mut declared = Declared::default();
    for path in mine {
        let Some(file) = files.code(path) else {
            continue;
        };
        for decl in &file.decls {
            declared.class(&decl.name, path);
        }
        for function in &file.functions {
            declared.function(function, path);
        }
    }
    declared
}

fn short(name: &str) -> &str {
    name.rsplit('\\').next().unwrap_or(name)
}

/// True for the file of a base class that almost each controller or view of
/// a framework app extends (31c, D571).
fn is_base(app: &App, path: &str) -> bool {
    let inside = below(&app.folder, path);
    match app.source {
        Source::Laravel => inside.ends_with("Http/Controllers/Controller.php"),
        Source::Cake => [
            "Controller/AppController.php",
            "View/AppView.php",
            "View/Helper/AppHelper.php",
        ]
        .iter()
        .any(|end| inside.ends_with(end)),
        Source::Symfony | Source::Package | Source::Plain => false,
    }
}

/// True when the file names the class only in `extends` and its `use`.
fn only_extends(file: &PhpFile, class: &ClassRef) -> bool {
    !class.used
        && file
            .decls
            .iter()
            .any(|decl| decl.extends.contains(&class.name))
}

#[cfg(test)]
mod tests;
