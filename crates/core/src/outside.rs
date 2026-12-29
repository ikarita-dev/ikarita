//! The code of the repository that is in no part of the map, because of its
//! place (39d): a submodule, and the files of Go and of Rust with no manifest
//! in a folder above. These readers start from the manifests, so they never
//! see such a file.

use std::collections::{BTreeMap, HashSet};

use ikarita_model::{NotLookedFor, Place, Tree};

use crate::not_read::is_skipped;

const SUBMODULE: &str = "the code of a git submodule, which is another repository";

/// The most submodules with a line of their own.
const SUBMODULES: usize = 5;

/// A language whose code is in a folder below a manifest.
struct Language {
    ending: &'static str,
    manifest: &'static str,
    text: &'static str,
}

const LANGUAGES: [Language; 2] = [
    Language {
        ending: ".go",
        manifest: "go.mod",
        text: "Go files outside a module",
    },
    Language {
        ending: ".rs",
        manifest: "Cargo.toml",
        text: "Rust files outside a Cargo package",
    },
];

/// Each fixed text of this module.
pub(crate) const TEXTS: [&str; 3] = [SUBMODULE, LANGUAGES[0].text, LANGUAGES[1].text];

/// The folders of tests, of examples and of helpers, which the map leaves out
/// in each language.
const LEFT_OUT: [&str; 9] = [
    "test",
    "tests",
    "example",
    "examples",
    "_examples",
    "bench",
    "benches",
    "fixtures",
    "scripts",
];

/// The entries of a tree.
pub(crate) fn outside(tree: &Tree) -> Vec<NotLookedFor> {
    let mut found = submodules(&tree.submodules);
    for language in &LANGUAGES {
        found.extend(loose(&tree.files, language));
    }
    found
}

fn submodules(paths: &[String]) -> Vec<NotLookedFor> {
    let named = paths.iter().take(SUBMODULES).map(|path| NotLookedFor {
        text: SUBMODULE.to_owned(),
        place: Some(Place::file(path)),
    });
    let more = paths.len().saturating_sub(SUBMODULES);
    let words = if more == 1 {
        "submodule, which is another repository"
    } else {
        "submodules, which are other repositories"
    };
    let more = (more > 0).then(|| NotLookedFor {
        text: format!("the code of {more} more git {words}"),
        place: None,
    });
    named.chain(more).collect()
}

/// One entry for each folder of the root that has such a file, at its first
/// one: the form of the other languages (D406).
fn loose(files: &[String], language: &Language) -> Vec<NotLookedFor> {
    let folder = |path: &str| {
        path.rsplit_once('/')
            .map_or("", |(folder, _)| folder)
            .to_owned()
    };
    let is_manifest = |path: &&String| {
        let name = path.rsplit('/').next();
        name == Some(language.manifest)
    };
    let manifests: HashSet<String> = files
        .iter()
        .filter(is_manifest)
        .map(|path| folder(path))
        .collect();
    let is_inside = |path: &str| {
        let mut own = path;
        while let Some((folder, _)) = own.rsplit_once('/') {
            if manifests.contains(folder) {
                return true;
            }
            own = folder;
        }
        manifests.contains("")
    };
    let mut first: BTreeMap<&str, &str> = BTreeMap::new();
    for path in files.iter().filter(|path| path.ends_with(language.ending)) {
        let top = path.split_once('/').map_or("", |(top, _)| top);
        if first.contains_key(top) || is_left_out(path) || is_skipped(path) || is_inside(path) {
            continue;
        }
        first.insert(top, path);
    }
    let places = first.into_values().map(Place::file);
    places
        .map(|place| NotLookedFor {
            text: language.text.to_owned(),
            place: Some(place),
        })
        .collect()
}

fn is_left_out(path: &str) -> bool {
    let mut names = path.split('/').rev();
    let file = names.next().unwrap_or_default();
    file.ends_with("_test.go") || file == "build.rs" || names.any(|name| LEFT_OUT.contains(&name))
}

#[cfg(test)]
mod tests {
    use ikarita_model::Tree;

    use super::outside;

    fn lines(files: &[&str], submodules: &[&str]) -> Vec<String> {
        let list = |own: &[&str]| own.iter().map(|own| (*own).to_owned()).collect();
        let tree = Tree {
            root: "/none".into(),
            files: list(files),
            submodules: list(submodules),
        };
        let line = |own: ikarita_model::NotLookedFor| {
            let place = own.place.map_or("-".to_owned(), |place| place.path);
            format!("{place}: {}", own.text)
        };
        outside(&tree).into_iter().map(line).collect()
    }

    #[test]
    fn code_with_no_manifest_above_has_one_line_for_each_folder_of_the_root() {
        let files = [
            "api/go.mod",
            "api/internal/a.go",
            "api/main.go",
            "tools/b/a.go",
            "tools/b/z.go",
            "tools/c.go",
            "worker/src/lib.rs",
        ];
        let expected = [
            "tools/b/a.go: Go files outside a module",
            "worker/src/lib.rs: Rust files outside a Cargo package",
        ];
        assert_eq!(lines(&files, &[]), expected);
        assert!(lines(&["Cargo.toml", "a/b/c.rs"], &[]).is_empty());
    }

    #[test]
    fn a_test_an_example_and_a_skipped_folder_have_no_line() {
        let files = [
            ".ci/a.go",
            "a_test.go",
            "build.rs",
            "examples/a.rs",
            "pkg/testdata/a.go",
            "pkg/tests/a.rs",
            "vendor/a/a.go",
        ];
        assert!(lines(&files, &[]).is_empty());
    }

    #[test]
    fn five_submodules_have_a_line_and_the_others_a_number() {
        let all = ["a", "b", "c", "d", "e", "f", "g"];
        let found = lines(&[], &all);
        assert_eq!(found.len(), 6);
        assert_eq!(
            found[0],
            "a: the code of a git submodule, which is another repository"
        );
        assert_eq!(
            found[5],
            "-: the code of 2 more git submodules, which are other repositories"
        );
        assert_eq!(lines(&[], &all[..5]).len(), 5);
        assert!(
            lines(&[], &all[..6])[5].ends_with("1 more git submodule, which is another repository")
        );
    }
}
