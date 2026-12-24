use std::collections::BTreeSet;

use ikarita_model::{NotLookedFor, Place};

use crate::entries::{ARGPARSE, COMMAND_NOT_FIXED, entry};
use crate::look::Look;
use crate::parse::{HOLE, Import, Named};
use crate::paths::{at_or_below, below, file_name, folder_of};
use crate::resolve::Spot;

mod graph;
mod groups;

const SCRIPT: &str = "python-script";
const DJANGO: &str = "django-command";
/// The file that `python -m parcel` runs.
const MAIN: &str = "__main__.py";

/// One command (32f, D633): what a person types, and the line of its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Command {
    pub label: String,
    pub pattern: &'static str,
    pub place: Place,
}

/// The commands of one App, and the entries of what the code does not say.
#[derive(Default)]
pub(crate) struct Commands {
    pub list: Vec<Command>,
    pub entries: Vec<NotLookedFor>,
}

impl Commands {
    /// The entry of a name that is not a fixed text, or of a program that no
    /// file says: one time for each line that has it.
    fn check(&mut self, text: &str, place: Place) {
        if text.contains(HOLE) {
            self.entries.push(entry(COMMAND_NOT_FIXED, Some(place)));
        }
    }

    fn add(&mut self, label: String, pattern: &'static str, place: Place) {
        self.list.push(Command {
            label,
            pattern,
            place,
        });
    }
}

/// The items that `from .cli import main` names.
fn items(look: &Look<'_>, path: &str, import: &Import) -> Vec<Spot> {
    let Named::Names(names) = &import.named else {
        return Vec::new();
    };
    let dots = usize::try_from(import.level).unwrap_or(0).min(64);
    let start = format!("{}{}", ".".repeat(dots), import.module);
    let between = if import.module.is_empty() { "" } else { "." };
    names
        .iter()
        .filter_map(|name| look.find(path, &format!("{start}{between}{name}")))
        .collect()
}

/// The programs of one App: how a person starts the code of a file.
struct Programs {
    /// The commands that the manifest installs, with what they start, and
    /// what the file of it imports.
    scripts: Vec<(String, Spot, Vec<Spot>)>,
    /// `python -m parcel`, with the file and what it imports.
    modules: Vec<(String, String, Vec<Spot>)>,
    /// `python manage.py`, the same.
    files: Vec<(String, String, Vec<Spot>)>,
}

/// The items that the imports of a file name.
fn imported(look: &Look<'_>, path: &str) -> Vec<Spot> {
    let imports = look.file(path).map_or(&[][..], |file| &file.imports);
    let mut found: Vec<Spot> = imports
        .iter()
        .flat_map(|import| items(look, path, import))
        .collect();
    found.retain(|spot| spot.path != path);
    found
}

impl Programs {
    fn new(look: &Look<'_>, at: usize, kept: &[&str]) -> Self {
        let app = &look.run.apps.list[at];
        let manifest = look.run.apps.manifest(at);
        let from = kept.first().copied().unwrap_or_default();
        let scripts = manifest.map_or(&[][..], |manifest| &manifest.scripts);
        let scripts = scripts
            .iter()
            .filter_map(|(name, target)| {
                // `parcel.cli:main [extra]`
                let target = target.split('[').next()?.trim();
                let spot = look.absolute(from, &target.replace(':', "."))?;
                let names = imported(look, &spot.path);
                Some((name.clone(), spot, names))
            })
            .collect();
        let modules = kept
            .iter()
            .filter(|path| file_name(path) == MAIN && folder_of(path) != app.folder)
            .filter_map(|path| {
                let folder = folder_of(path);
                let roots = look.search.modules.roots(at);
                let root = roots
                    .iter()
                    .filter(|root| *root != folder && at_or_below(root, folder))
                    .max_by_key(|root| root.len())?;
                let dotted = below(root, folder).replace('/', ".");
                Some((
                    format!("python -m {dotted}"),
                    (*path).to_owned(),
                    imported(look, path),
                ))
            })
            .collect();
        let files = kept
            .iter()
            .filter(|path| look.file(path).is_some_and(|file| file.web.runs))
            .filter(|path| file_name(path) != MAIN)
            .map(|path| {
                let program = format!("python {}", below(&app.folder, path));
                (program, (*path).to_owned(), imported(look, path))
            })
            .collect();
        Programs {
            scripts,
            modules,
            files,
        }
    }

    /// The programs that start an item of a file.
    fn of(&self, path: &str, name: &str) -> Vec<String> {
        let exact = |spot: &Spot| spot.path == path && spot.name.as_deref() == Some(name);
        let scripts = |test: &dyn Fn(&Spot, &[Spot]) -> bool| -> Vec<String> {
            let found = self
                .scripts
                .iter()
                .filter(|(_, spot, names)| test(spot, names));
            found.map(|(script, ..)| script.clone()).collect()
        };
        let programs = |list: &[(String, String, Vec<Spot>)]| -> Vec<String> {
            list.iter()
                .filter(|(_, main, names)| main == path || names.iter().any(exact))
                .map(|(program, ..)| program.clone())
                .collect()
        };
        let mut found = scripts(&|spot, _| exact(spot));
        if found.is_empty() {
            // `main` of the same file starts the group, else `main` of a
            // file that imports it.
            found = scripts(&|spot, _| spot.path == path);
        }
        if found.is_empty() {
            found = scripts(&|_, names| names.iter().any(exact));
        }
        if found.is_empty() {
            found = programs(&self.modules);
        }
        if found.is_empty() {
            found = programs(&self.files);
        }
        found
    }
}

/// The name of a command of Django: the file `close_orders.py` in
/// `management/commands/`.
fn of_django(look: &Look<'_>, path: &str) -> Option<Command> {
    let name = file_name(path).strip_suffix(".py")?;
    let folder = folder_of(path);
    if name.starts_with('_') || !folder.ends_with("management/commands") {
        return None;
    }
    let classes = &look.file(path)?.classes;
    let class = classes.iter().find(|class| class.name == "Command")?;
    Some(Command {
        label: format!("manage.py {name}"),
        pattern: DJANGO,
        place: Place::line(path, class.line),
    })
}

/// The commands of one App.
pub(crate) fn commands(look: &Look<'_>, at: usize, kept: &[&str]) -> Commands {
    let app = &look.run.apps.list[at].folder;
    let programs = Programs::new(look, at, kept);
    let mut found = Commands::default();
    let mut started: BTreeSet<&str> = BTreeSet::new();
    for (name, spot, _) in &programs.scripts {
        started.insert(&spot.path);
        let code = spot.name.as_deref().and_then(|item| {
            let value = || {
                let sets = &look.file(&spot.path)?.web.sets;
                let set = sets.iter().find(|set| set.name == item)?;
                Some(Place::line(&spot.path, set.line))
            };
            look.code(&spot.path, item).or_else(value)
        });
        let place = code.unwrap_or_else(|| Place::file(&spot.path));
        found.add(name.clone(), SCRIPT, place);
    }
    groups::commands(look, app, kept, &programs, &mut found);
    for (program, path, names) in &programs.modules {
        // A script of the manifest starts the same code.
        let same = names.iter().any(|name| {
            let mut scripts = programs.scripts.iter();
            scripts.any(|(_, spot, _)| spot == name)
        });
        if !same && !started.contains(path.as_str()) {
            found.add(program.clone(), SCRIPT, Place::file(path));
        }
    }
    for path in kept {
        found.list.extend(of_django(look, path));
        let argparse = look.file(path).and_then(|file| file.web.argparse);
        if let Some(line) = argparse {
            let place = Place::line(path, line);
            found.entries.push(entry(ARGPARSE, Some(place)));
        }
    }
    found
}

#[cfg(test)]
mod tests;
