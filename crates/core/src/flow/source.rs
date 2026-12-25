//! The folder of the code of an App (`src/`), and the box that holds each
//! path in it.

use std::collections::HashSet;

/// The folder of the code of an App, and what is directly in it.
pub(super) struct Source<'a> {
    pub folder: &'a str,
    /// The names of the folders: `orders.rs` with `orders/` is one box.
    folders: HashSet<&'a str>,
}

impl<'a> Source<'a> {
    pub(super) fn new(folder: &'a str, files: &[&'a str]) -> Self {
        let mut source = Source {
            folder,
            folders: HashSet::new(),
        };
        let inside = files.iter().filter_map(|file| source.inside(file));
        source.folders = inside
            .filter_map(|rest| Some(rest.split_once('/')?.0))
            .collect();
        source
    }

    fn inside<'p>(&self, path: &'p str) -> Option<&'p str> {
        path.strip_prefix(self.folder)?.strip_prefix('/')
    }

    /// The folder or the file directly in `src/` that holds a path.
    pub(super) fn child(&self, path: &str) -> Option<String> {
        let rest = self.inside(path)?;
        if let Some((folder, _)) = rest.split_once('/') {
            return Some(format!("{folder}/"));
        }
        let stem = rest.rsplit_once('.').map_or(rest, |(stem, _)| stem);
        Some(if self.folders.contains(stem) {
            format!("{stem}/")
        } else {
            rest.to_owned()
        })
    }
}
