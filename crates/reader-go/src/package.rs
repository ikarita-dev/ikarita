//! The parts of the Go reader (05a, "Go modules", "Go packages", "The
//! files of each part", "A file that does not parse"; 05b,
//! "Descriptions" and "Tags").

use std::path::{Path, PathBuf};

use ikarita_model::{NotLookedFor, Output, PartFact, Place, ReaderError, StableName, Text};

use crate::child::{GoPackages, PackageFiles};
use crate::kinds::{GO_MODULE, GO_PACKAGE};
use crate::modules::{Module, Package};
use crate::parse::{GoFile, GoParser};
use crate::patterns::{self, GoSource, Searches};
use crate::tags::tag_of;

/// The largest Go file that the reader parses (05a): a larger file does
/// not parse, and is not read.
pub(crate) const LIMIT: u64 = 8 << 20;

/// The bytes of a Go file and the count of its tokens, or `None` when it
/// is larger than `LIMIT` or has more than `tokens::TOKENS` tokens.
///
/// # Errors
///
/// `ReadFailed` when the file cannot be read.
pub(crate) fn go_file_bytes(
    root: &Path,
    path: &str,
) -> Result<Option<(Vec<u8>, usize)>, ReaderError> {
    let full = root.join(path);
    let failed = |error: std::io::Error| ReaderError::ReadFailed {
        path: path.to_owned(),
        message: error.to_string(),
    };
    if std::fs::metadata(&full).map_err(failed)?.len() > LIMIT {
        return Ok(None);
    }
    let bytes = std::fs::read(&full).map_err(failed)?;
    Ok(within_tokens(bytes))
}

/// The bytes of a Go file and the count of its tokens, or `None` when it
/// has more than `tokens::TOKENS` tokens.
fn within_tokens(bytes: Vec<u8>) -> Option<(Vec<u8>, usize)> {
    let count = crate::tokens::count(&bytes);
    (count <= crate::tokens::TOKENS).then_some((bytes, count))
}

/// A Go package that is a part, with the files that give facts from
/// their content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReadPackage {
    pub part: PartFact,
    /// `<module path>/<short path>`, or the module path for `.`.
    pub import_path: String,
    /// The built files that parse and have the name of the package, with
    /// their facts, in byte order.
    pub content: Vec<(String, GoFile)>,
    /// The built files that do not parse.
    pub broken: Vec<String>,
    /// The built files that a limit refused (05a).
    pub refused: Vec<String>,
    /// The built files whose package clause has a different name.
    pub second: Vec<String>,
    /// The entries of the cases that a pattern cannot read (05c).
    pub pattern_entries: Vec<NotLookedFor>,
}

/// The built files of a package, as the reader reads them one by one.
#[derive(Default)]
pub(crate) struct Files {
    /// The files that parse and have the name of the package.
    pub content: Vec<(String, GoFile)>,
    /// The same files, for the patterns.
    pub sources: Vec<GoSource>,
    pub broken: Vec<String>,
    /// The files that a limit refused: their size or their tokens.
    pub refused: Vec<String>,
    pub second: Vec<String>,
    /// The tokens of the kept syntax trees: at most `patterns::KEEP`.
    pub kept: usize,
    /// The searches of the patterns: their first sweep runs on each tree
    /// while the reader holds it (05a, "The memory of the reader").
    pub searches: Searches,
}

impl Files {
    /// Adds one built file: its bytes and the count of its tokens, or
    /// `None` when a limit refused it, and its full path.
    pub(crate) fn add(
        &mut self,
        parser: &mut GoParser,
        name: &str,
        path: &str,
        read: Option<(Vec<u8>, usize)>,
        full: PathBuf,
    ) {
        let Some((bytes, count)) = read else {
            self.refused.push(path.to_owned());
            return;
        };
        match parser.parse_with_tree(&bytes) {
            None => self.broken.push(path.to_owned()),
            // A name that differs from `Name` of `go` is a second package
            // name; with no `Name`, no file is.
            Some((file, _)) if !name.is_empty() && file.package != name => {
                self.second.push(path.to_owned());
            }
            Some((file, syntax)) => {
                let imports = file.imports.iter().filter_map(|i| i.path.clone());
                let imports = imports.collect();
                self.searches.first(self.sources.len(), path, &syntax);
                // A tree past the budget is dropped now, and parsed again
                // when a pattern visits the file (05a).
                self.sources.push(if self.kept + count <= patterns::KEEP {
                    self.kept += count;
                    GoSource::kept(path.to_owned(), imports, syntax)
                } else {
                    GoSource::on_disk(path.to_owned(), imports, full)
                });
                self.content.push((path.to_owned(), file));
            }
        }
    }
}

/// Reads the built files of a package with at least one built file, and
/// makes its part. The files are read in the parse child (05a, "The
/// parse child").
///
/// # Errors
///
/// `ReadFailed` when a file of the list cannot be read; `Internal` when
/// a parse child fails.
pub(crate) fn read_package(
    packages: &mut GoPackages,
    module: &Module,
    package: &Package,
) -> Result<ReadPackage, ReaderError> {
    let PackageFiles {
        content,
        broken,
        refused,
        second,
        entry_points,
        pattern_entries,
    } = packages.read(&package.name, &package.built)?;
    let doc = package_doc(&content);
    let code = doc
        .as_ref()
        .map(|doc| doc.place.path.clone())
        .or_else(|| package.built.first().cloned())
        .unwrap_or_default();
    let mut part = PartFact::new(
        StableName::of_go_package(&package.folder),
        &GO_PACKAGE,
        &package.short,
        Place::file(&code),
    );
    part.parent = Some(module.name.clone());
    part.outputs = vec![if package.name == "main" {
        Output::Binary
    } else {
        Output::Library
    }];
    part.doc_comment = doc;
    part.tags = content
        .iter()
        .flat_map(|(_, file)| &file.imports)
        .filter_map(|import| import.path.as_deref().and_then(tag_of))
        .map(str::to_owned)
        .collect();
    part.own_files = package
        .built
        .iter()
        .chain(&package.other)
        .cloned()
        .collect();
    part.folder = Some(package.folder.clone());
    part.entry_points = entry_points;
    part.sort();
    let import_path = if package.short == "." {
        module.path.clone()
    } else {
        format!("{}/{}", module.path, package.short)
    };
    Ok(ReadPackage {
        part,
        import_path,
        content,
        broken,
        refused,
        second,
        pattern_entries,
    })
}

/// The package doc comment (05b, steps 1, 5 and 6): the text of each file
/// that has one, in byte order, joined with one empty line; the place and
/// the last line of the first such file.
fn package_doc(content: &[(String, GoFile)]) -> Option<Text> {
    let mut docs = content
        .iter()
        .filter_map(|(path, file)| file.doc.as_ref().map(|doc| (path, doc)));
    let (path, first) = docs.next()?;
    let mut text = first.text.clone();
    for (_, doc) in docs {
        text.push_str("\n\n");
        text.push_str(&doc.text);
    }
    Some(Text {
        text,
        place: Place::line(path, first.first_line),
        last_line: first.last_line,
    })
}

/// The part of a Go module (05a, "Go modules"): its label, its `go.mod`,
/// and the doc comment of its root package.
pub(crate) fn module_part(module: &Module, packages: &[ReadPackage]) -> PartFact {
    let label = if module.folder.as_str() == "." {
        module.path.as_str()
    } else {
        module.folder.as_str()
    };
    let mut part = PartFact::new(
        module.name.clone(),
        &GO_MODULE,
        label,
        Place::file(&module.go_mod),
    );
    part.doc_comment = packages
        .iter()
        .find(|package| {
            package.part.parent.as_ref() == Some(&module.name) && package.part.label == "."
        })
        .and_then(|package| package.part.doc_comment.clone());
    part.own_files = vec![module.go_mod.clone()];
    part.folder = Some(module.folder.clone());
    part
}

#[cfg(test)]
mod tests;
