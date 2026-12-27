//! The files that say which parts there are and that nobody can read now
//! (29a, D985): the ones of the readers, and each manifest with nothing in
//! it.

use std::collections::BTreeMap;
use std::fs;

use ikarita_model::{Tree, Unread, read_start};

use crate::run::ReaderFacts;

/// The names of the manifests. An empty one can be valid for its language,
/// but a person who empties it is in the middle of an edit.
const MANIFESTS: [&str; 15] = [
    "Cargo.toml",
    "Gemfile",
    "Pipfile",
    "composer.json",
    "go.mod",
    "go.work",
    "jsconfig.json",
    "package.json",
    "pyproject.toml",
    "recurring.yml",
    "tsconfig.json",
    "vercel.json",
    "wrangler.json",
    "wrangler.jsonc",
    "wrangler.toml",
];

/// The folders that no reader opens (03a).
const SKIPPED: [&str; 4] = ["testdata", "node_modules", "target", "vendor"];

/// An empty file can have a byte order mark and some lines with nothing.
const MOST_EMPTY: u64 = 64;

/// The most bytes that the search for a conflict of git reads.
const EXPLAINED: u64 = 1 << 20;

/// The files that a reader could not read and the empty manifests, in byte
/// order, each one time.
pub(crate) fn unread(tree: &Tree, all: &[ReaderFacts]) -> Vec<Unread> {
    let empty = tree.files.iter().filter(|path| {
        is_manifest(path) && {
            let file = tree.root.join(path);
            fs::metadata(&file).is_ok_and(|meta| meta.len() <= MOST_EMPTY)
                && fs::read(&file).is_ok_and(|bytes| is_empty(&bytes))
        }
    });
    let mut files: BTreeMap<&str, Unread> = empty
        .map(|path| (path.as_str(), Unread::because(path, None, "it is empty")))
        .collect();
    for file in all.iter().flat_map(|own| &own.facts.unread) {
        files.entry(&file.path).or_insert_with(|| file.clone());
    }
    let mut files: Vec<Unread> = files.into_values().collect();
    for file in &mut files {
        if let Ok(bytes) = read_start(&tree.root.join(&file.path), EXPLAINED) {
            explain(file, &String::from_utf8_lossy(&bytes));
        }
    }
    files
}

/// A conflict of git is the most usual fault, and its line says more than
/// the words of a parser. A file with `{{` or `<%` and no conflict is a
/// template.
fn explain(file: &mut Unread, text: &str) {
    let conflict = (1..)
        .zip(text.lines())
        .find(|(_, line)| line.starts_with("<<<<<<< "));
    if let Some((line, _)) = conflict {
        file.line = Some(line);
        file.reason = Some("a conflict of git".to_owned());
    } else {
        file.template = text.contains("{{") || text.contains("<%");
    }
}

fn is_manifest(path: &str) -> bool {
    let mut names: Vec<&str> = path.split('/').collect();
    let name = names.pop().unwrap_or_default();
    (MANIFESTS.contains(&name) || name.ends_with(".gemspec"))
        && names
            .iter()
            .all(|name| !name.starts_with('.') && !SKIPPED.contains(name))
}

fn is_empty(bytes: &[u8]) -> bool {
    bytes
        .strip_prefix(b"\xEF\xBB\xBF")
        .unwrap_or(bytes)
        .trim_ascii()
        .is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_counts_by_its_name_outside_the_skipped_folders() {
        for path in ["Gemfile", "pay/pay.gemspec", "a/b/pyproject.toml"] {
            assert!(is_manifest(path), "{path}");
        }
        for path in [
            "a/requirements.txt",
            "node_modules/a/package.json",
            ".cache/package.json",
            "src/main.rs",
        ] {
            assert!(!is_manifest(path), "{path}");
        }
    }

    #[test]
    fn a_conflict_has_its_line_and_a_template_is_no_fault() {
        let mut file = Unread::file("a/package.json");
        explain(&mut file, "{\n<<<<<<< HEAD\n{{x}}\n");
        assert_eq!(
            file,
            Unread::because("a/package.json", Some(2), "a conflict of git")
        );
        let mut file = Unread::file("a/package.json");
        explain(&mut file, "{\"name\": \"{{name}}\"}");
        assert!(file.template);
    }

    #[test]
    fn spaces_and_a_byte_order_mark_are_nothing() {
        for bytes in [&b""[..], b"\n \t\r\n", b"\xEF\xBB\xBF\n"] {
            assert!(is_empty(bytes));
        }
        assert!(!is_empty(b"{}"));
    }
}
