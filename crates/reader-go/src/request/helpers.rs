//! The packages that only help the tests (33e): Go does not say so in the
//! name of a file, as it does for `_test.go`.

use std::collections::BTreeSet;

use ikarita_model::Output;

use crate::package::ReadPackage;

/// The packages that import `testing` in a built file, when only packages of
/// the same type use them. Their place is the one in `packages`. A program
/// can import `testing` for itself, so it is none.
pub(crate) fn test_helpers(packages: &[ReadPackage]) -> BTreeSet<usize> {
    let imports = |at: usize| {
        let files = packages[at].content.iter();
        let imports = files.flat_map(|(_, file)| &file.imports);
        imports.filter_map(|own| own.path.as_deref())
    };
    let is_test = |path: &str| path == "testing" || path.starts_with("testing/");
    let is_program = |at: usize| packages[at].part.outputs.contains(&Output::Binary);
    let all = 0..packages.len();
    let mut found: BTreeSet<usize> = all
        .filter(|&at| !is_program(at) && imports(at).any(is_test))
        .collect();
    loop {
        let others = (0..packages.len()).filter(|at| !found.contains(at));
        let used: BTreeSet<&str> = others.flat_map(imports).collect();
        let before = found.len();
        found.retain(|&at| !used.contains(packages[at].import_path.as_str()));
        if found.len() == before {
            return found;
        }
    }
}
