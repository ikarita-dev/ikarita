//! The folder of the code of an App, and the box that holds each path in it:
//! `src/`, or the folder of a module whose code is in several folders.

use std::collections::HashSet;

use ikarita_model::Part;

/// The box of the files directly in the folder of a module that no request
/// reaches.
pub(super) const OTHERS: &str = "other files";

/// The folder of the code of an App, and what is directly in it.
pub(super) struct Source<'a> {
    pub folder: &'a str,
    /// The names of the folders: `orders.rs` with `orders/` is one box.
    folders: HashSet<&'a str>,
    /// What only a module has (33e, "The picture").
    module: Option<Module<'a>>,
}

#[derive(Default)]
struct Module<'a> {
    /// The folders with no code of their own: `internal/`. Each folder in
    /// them is a box.
    open: HashSet<&'a str>,
    /// The files directly in the module that are boxes.
    files: HashSet<&'a str>,
}

/// The path of a name in a folder; `.` is the root folder.
pub(super) fn joined(folder: &str, name: &str) -> String {
    if folder == "." {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// The path from a folder; `.` is the root folder.
pub(super) fn inside<'p>(folder: &str, path: &'p str) -> Option<&'p str> {
    if folder == "." {
        return Some(path);
    }
    path.strip_prefix(folder)?.strip_prefix('/')
}

impl<'a> Source<'a> {
    pub(super) fn new(folder: &'a str, files: &[&'a str]) -> Self {
        let rests = files.iter().filter_map(|file| inside(folder, file));
        Source {
            folder,
            folders: rests
                .filter_map(|rest| Some(rest.split_once('/')?.0))
                .collect(),
            module: None,
        }
    }

    /// A module: its code is in the folder of its manifest and in several
    /// folders below. `is_reached` is true for a file on the path of a
    /// request.
    pub(super) fn of_module(
        folder: &'a str,
        code: &[&'a str],
        is_reached: impl Fn(&str) -> bool,
    ) -> Self {
        let mut source = Source::new(folder, code);
        let rests = || code.iter().filter_map(|file| inside(folder, file));
        let mut module = Module::default();
        module.open.clone_from(&source.folders);
        for rest in rests() {
            match rest.split_once('/') {
                Some((top, below)) if !below.contains('/') => {
                    module.open.remove(top);
                }
                _ => {}
            }
        }
        let reached = code.iter().filter(|file| is_reached(file));
        module.files = reached
            .filter_map(|file| inside(folder, file).filter(|rest| !rest.contains('/')))
            .collect();
        source.module = Some(module);
        source
    }

    pub(super) fn is_module(&self) -> bool {
        self.module.is_some()
    }

    /// The folder or the file directly in `src/` that holds a path.
    pub(super) fn child(&self, path: &str) -> Option<String> {
        let rest = inside(self.folder, path)?;
        if let Some((folder, below)) = rest.split_once('/') {
            let next = self
                .module
                .as_ref()
                .filter(|module| module.open.contains(folder))
                .and_then(|_| below.split_once('/'));
            return Some(match next {
                Some((next, _)) => format!("{folder}/{next}/"),
                None => format!("{folder}/"),
            });
        }
        if let Some(module) = &self.module {
            let own = if module.files.contains(rest) {
                rest
            } else {
                OTHERS
            };
            return Some(own.to_owned());
        }
        let stem = rest.rsplit_once('.').map_or(rest, |(stem, _)| stem);
        Some(if self.folders.contains(stem) {
            format!("{stem}/")
        } else {
            rest.to_owned()
        })
    }

    /// True for the part that is the folder of a module itself: its files
    /// are in several boxes.
    pub(super) fn is_split(&self, part: &Part) -> bool {
        self.is_module() && part.name.key() == self.folder
    }

    /// True when the part is the folder of a box of a module.
    pub(super) fn is_box(&self, part: &Part, name: &str) -> bool {
        let folder = name.strip_suffix('/');
        self.is_module()
            && folder.is_some_and(|folder| part.name.key() == joined(self.folder, folder))
    }
}
