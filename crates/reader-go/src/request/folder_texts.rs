//! The texts of the served folders that one file alone does not say (33e,
//! D869): the constants of the other files and packages come from the
//! outlines.

use std::collections::HashMap;

use super::index::Index;
use super::outline::Step;
use super::values::Values;
use crate::package::ReadPackage;

/// The names of the calls that serve a folder (28a).
const SERVES: [&str; 8] = [
    "Dir",
    "DirFS",
    "LocalFile",
    "Static",
    "StaticFile",
    "ServeFile",
    "File",
    "New",
];

/// The text of the path of each open served folder, with its holes, by its
/// file and its line.
pub(crate) fn open_texts(packages: &[ReadPackage]) -> HashMap<(&str, u32), String> {
    let mut texts = HashMap::new();
    let mut files = packages.iter().flat_map(|package| &package.content);
    if files.all(|(_, file)| file.folders.serve_open.is_empty()) {
        return texts;
    }
    let index = Index::new(packages);
    let values = Values::new(&index);
    let files: Vec<_> = packages.iter().flat_map(|own| &own.content).collect();
    for (function, source) in index.functions.iter().enumerate() {
        let (path, file) = files[source.file];
        let open = &file.folders.serve_open;
        for step in source.item.steps.iter().filter(|_| !open.is_empty()) {
            let Step::Call(call) = step else {
                continue;
            };
            let is_open = open.iter().any(|own| own.line == call.line);
            let Some(Step::Select(_, name)) = index.step(function, call.callee) else {
                continue;
            };
            if !is_open || !SERVES.contains(&name.as_str()) {
                continue;
            }
            // The folder is the last text: `Static("/files", folder)`.
            if let Some(at) = call.args.iter().rev().copied().flatten().next() {
                texts
                    .entry((path.as_str(), call.line))
                    .or_insert_with(|| values.text(function, at));
            }
        }
    }
    texts
}
