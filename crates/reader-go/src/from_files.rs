//! The Go module and its packages from the files alone (05a, "When go
//! cannot answer"): the same list as `go list` gives, for a `go.mod` that
//! asks for a newer Go than the installed one and for a computer with no
//! `go`.

use std::collections::BTreeMap;
use std::io::Read;

use ikarita_model::Tree;

use crate::constraint::{file_is_built, header};
use crate::golist::ListedPackage;
use crate::gomod::GoMod;
use crate::paths::{file_name, folder_of, is_inside, is_skipped};

/// The most bytes that the reader reads of one file: the header is at its
/// start (05a, the limit of 8 MiB).
const MOST: u64 = 8 * 1024 * 1024;

/// The files of one folder, and the name of its package.
#[derive(Default)]
struct Found {
    package: ListedPackage,
    /// True when `go` accepts the import path of the folder.
    accepted: bool,
}

/// The packages of the Go module in `folder`, in the order of their
/// import paths, as `go list` gives them. `nested` are the folders of the
/// other `go.mod` files.
pub(crate) fn packages(
    tree: &Tree,
    folder: &str,
    module: &GoMod,
    nested: &[&str],
) -> Vec<ListedPackage> {
    let inner: Vec<&str> = nested
        .iter()
        .copied()
        .filter(|other| *other != folder && is_inside(other, folder))
        .collect();
    let mut found: BTreeMap<String, Found> = BTreeMap::new();
    for path in &tree.files {
        let name = file_name(path);
        if !name.ends_with(".go") || !is_inside(path, folder) || is_skipped(path) {
            continue;
        }
        if inner.iter().any(|other| is_inside(path, other)) {
            continue;
        }
        let at = folder_of(path);
        let short = match folder {
            _ if at == folder => "",
            "." => at,
            _ => at
                .strip_prefix(folder)
                .and_then(|rest| rest.strip_prefix('/'))
                .unwrap_or_default(),
        };
        if module.ignores(short) {
            continue;
        }
        let import_path = if short.is_empty() {
            module.path.clone()
        } else {
            format!("{}/{short}", module.path)
        };
        let item = found.entry(import_path.clone()).or_insert_with(|| Found {
            accepted: is_import_path(short),
            package: ListedPackage {
                import_path,
                ..ListedPackage::default()
            },
        });
        if item.accepted {
            add(&mut item.package, name, &text(tree, path));
        }
    }
    found
        .into_values()
        // `./...` does not give a folder in which each file is excluded.
        .filter(|item| {
            let package = &item.package;
            !item.accepted || !package.go_files.is_empty() || !package.test_go_files.is_empty()
        })
        .map(|item| item.package)
        .collect()
}

/// Puts one file into the lists of its package. A file with `import "C"`
/// is a built file too, so `CgoFiles` stays empty; a file of an external
/// test package goes with the other test files.
fn add(package: &mut ListedPackage, name: &str, text: &str) {
    if name.starts_with(['_', '.']) {
        return;
    }
    let header = header(text);
    // `go` puts a file of `package documentation` with the ignored files.
    if !file_is_built(name, &header) || header.package.as_deref() == Some("documentation") {
        package.ignored_go_files.push(name.to_owned());
        return;
    }
    let test = name.ends_with("_test.go");
    if package.name.is_empty()
        && let Some(own) = &header.package
    {
        let own = match own.strip_suffix("_test") {
            Some(tested) if test => tested,
            _ => own,
        };
        own.clone_into(&mut package.name);
    }
    if test {
        package.test_go_files.push(name.to_owned());
    } else {
        package.go_files.push(name.to_owned());
    }
}

/// The start of a file, at most `MOST` bytes; empty when it cannot be
/// read, as the parse then says.
fn text(tree: &Tree, path: &str) -> String {
    let mut bytes = Vec::new();
    if let Ok(file) = std::fs::File::open(tree.root.join(path)) {
        let _ = file.take(MOST).read_to_end(&mut bytes);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// True when `go` accepts the path of the folder in the module as the end
/// of an import path (`module.CheckImportPath`).
fn is_import_path(short: &str) -> bool {
    short.is_empty()
        || short.split('/').all(|name| {
            !name.is_empty()
                && !name.ends_with('.')
                && !is_windows_name(name)
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-._~+".contains(c))
        })
}

/// True for a name that Windows keeps for itself, with or without an
/// extension: `go` refuses it, and also a short name of Windows (`a~1`).
fn is_windows_name(name: &str) -> bool {
    const NAMES: [&str; 22] = [
        "con", "aux", "nul", "prn", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
        "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
    ];
    let stem = name.split('.').next().unwrap_or_default();
    let short = stem
        .rsplit_once('~')
        .is_some_and(|(_, tail)| !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()));
    short || NAMES.contains(&stem.to_ascii_lowercase().as_str())
}
