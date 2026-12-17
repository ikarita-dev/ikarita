//! The languages that no reader reads (D209, D230): the core counts the
//! files of the tree by their extension, with a fixed table, and leaves
//! out the files in a skipped path (03a). A language whose reader comes
//! later leaves the table with that reader.

use std::collections::BTreeMap;

use ikarita_model::{LeftOut, NotRead, PartFact};

/// The skipped folders of 03a, besides each name that starts with `.`.
const SKIPPED: [&str; 4] = ["testdata", "node_modules", "target", "vendor"];

/// The extensions, in lowercase, of each language that no reader reads.
const LANGUAGES: &[(&str, &[&str])] = &[
    ("Astro", &["astro"]),
    ("C", &["c", "h"]),
    ("C#", &["cs"]),
    ("C++", &["cc", "cpp", "cxx", "hh", "hpp", "hxx"]),
    ("Clojure", &["clj", "cljs", "cljc"]),
    ("Dart", &["dart"]),
    ("Elixir", &["ex", "exs"]),
    ("Elm", &["elm"]),
    ("Erlang", &["erl", "hrl"]),
    ("F#", &["fs", "fsx"]),
    ("Groovy", &["groovy"]),
    ("Haskell", &["hs"]),
    ("Java", &["java"]),
    ("Julia", &["jl"]),
    ("Kotlin", &["kt", "kts"]),
    ("Lua", &["lua"]),
    ("OCaml", &["ml", "mli"]),
    ("Objective-C", &["mm"]),
    ("PHP", &["php"]),
    ("Perl", &["pl", "pm"]),
    ("PowerShell", &["ps1"]),
    ("Python", &["py"]),
    ("Ruby", &["rb"]),
    ("Scala", &["scala"]),
    ("Shell", &["sh", "bash", "zsh"]),
    ("Svelte", &["svelte"]),
    ("Swift", &["swift"]),
    ("Vue", &["vue"]),
    ("Zig", &["zig"]),
];

/// True when a folder of the path has a skipped name (03a).
fn is_skipped(path: &str) -> bool {
    let mut names: Vec<&str> = path.split('/').collect();
    names.pop();
    names
        .iter()
        .any(|name| name.starts_with('.') || SKIPPED.contains(name))
}

/// Each language of the table that the files have, with its number of
/// files, in byte order of language.
pub(crate) fn not_read(files: &[String]) -> Vec<NotRead> {
    let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
    for path in files.iter().filter(|path| !is_skipped(path)) {
        let name = path.rsplit('/').next().unwrap_or(path);
        let Some((_, extension)) = name.rsplit_once('.') else {
            continue;
        };
        let extension = extension.to_ascii_lowercase();
        if let Some((language, _)) = LANGUAGES
            .iter()
            .find(|(_, extensions)| extensions.contains(&extension.as_str()))
        {
            *counts.entry(language).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .map(|(language, files)| NotRead {
            language: language.to_owned(),
            files,
        })
        .collect()
}

/// The left-out files of each App that its reader counts (19b, D203).
pub(crate) fn left_out(parts: &[&PartFact]) -> Vec<LeftOut> {
    parts
        .iter()
        .flat_map(|part| {
            part.left_out.iter().map(|(reason, files)| LeftOut {
                app: part.name.clone(),
                reason: *reason,
                files: *files,
            })
        })
        .filter(|item| item.files > 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::not_read;

    #[test]
    fn each_language_with_its_files_and_no_skipped_path() {
        let files: Vec<String> = [
            "a.py",
            "b/c.PY",
            "src/Menu.vue",
            "x.rs",
            "y.go",
            "z.ts",
            ".github/a.sh",
            "testdata/b.sh",
            "build.sh",
            "Makefile",
            "a.h",
        ]
        .map(str::to_owned)
        .to_vec();
        let found: Vec<(String, u32)> = not_read(&files)
            .into_iter()
            .map(|item| (item.language, item.files))
            .collect();
        assert_eq!(
            found,
            [
                ("C".to_owned(), 1),
                ("Python".to_owned(), 2),
                ("Shell".to_owned(), 1),
                ("Vue".to_owned(), 1)
            ]
        );
    }
}
