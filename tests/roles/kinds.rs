//! No kind of a language is in the core or in the view (D204): the test
//! takes the kinds that the readers of the tool declare, and fails when the
//! code of the core or of the view names one of them. The stable names of
//! v0 are the one exception (ticket 16), and they are in the model (02d).

use std::fs;
use std::path::{Path, PathBuf};

use ikarita_model::{PartKind, Role};

/// The words of a kind that are also words of the page itself: the tree
/// of the page shows the folders of the files (12d), and the word of the
/// kind `js-folder` is the same English word. The others are reasons of the
/// list "Parts" for files of each language.
const PAGE_WORDS: [&str; 4] = ["folder", "routes", "settings", "templates"];

/// The folders that know only the roles.
const FOLDERS: [&str; 3] = ["crates/core/src", "crates/view/src", "crates/view/files"];

/// The kinds that the readers declare. A kind whose value is also the
/// machine value of an output (the Rust kind `binary` and the output
/// `binary`, D366) is left out: the core and the view name the output.
fn declared() -> Vec<PartKind> {
    ikarita::readers::readers()
        .iter()
        .flat_map(|reader| reader.kinds().iter().copied())
        .filter(|kind| {
            !ikarita_model::Output::ALL
                .iter()
                .any(|output| output.as_str() == kind.value)
        })
        .collect()
}

/// Each file of the folder, at any depth, that is not a file of tests.
fn files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("a folder").flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "tests" || name == "tests.rs" || name.ends_with("_tests.rs") {
            continue;
        }
        if path.is_dir() {
            files(&path, found);
        } else {
            found.push(path);
        }
    }
}

/// The lines of the code that name a kind: its machine value or its word
/// as a whole string, the start of a stable name of the kind, or a reader.
/// A comment and a module of tests at the end of a file do not count.
fn findings(text: &str, kinds: &[PartKind]) -> Vec<String> {
    let code = text.split("#[cfg(test)]\nmod tests {").next();
    let names_a_kind = |line: &str| {
        line.contains("ReaderId::")
            || ['"', '\'', '`'].iter().any(|quote| {
                kinds.iter().any(|kind| {
                    let value = kind.value;
                    let word = !PAGE_WORDS.contains(&kind.word);
                    line.contains(&format!("{quote}{value}{quote}"))
                        || line.contains(&format!("{quote}{value}:"))
                        || (word && line.contains(&format!("{quote}{}{quote}", kind.word)))
                        || (word && line.contains(&format!("{quote}{} {{", kind.word)))
                        || (word && line.contains(&format!("{quote}{} ${{", kind.word)))
                })
            })
    };
    code.unwrap_or_default()
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .filter(|line| names_a_kind(line))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_core_and_the_view_name_no_kind_of_a_language() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let kinds = declared();
    let mut all = Vec::new();
    for folder in FOLDERS {
        files(&root.join(folder), &mut all);
    }
    assert!(all.len() > 80, "the folders have files");
    let mut found = Vec::new();
    for path in all {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for line in findings(&text, &kinds) {
            found.push(format!("{}: {}", path.display(), line.trim()));
        }
    }
    assert!(
        found.is_empty(),
        "use the role and the word of the part (02a, D204):\n{}",
        found.join("\n")
    );
}

#[test]
fn a_kind_that_comes_back_is_found() {
    let kinds = declared();
    for line in [
        "  if (part.kind === 'go-module') return 1;",
        "    \"crate\" => 1,",
        "    if name.starts_with(\"module:\") {",
        "  return `crate ${part.label}`;",
        "  const word = 'D1 database';",
        "        ReaderId::Rust => true,",
    ] {
        assert_eq!(findings(line, &kinds), [line], "{line}");
    }
    for line in [
        "  // The shape of a 'crate'.",
        "  if (part.role === 'app') return 1;",
        "#[cfg(test)]\nmod tests {\n    \"crate\"",
    ] {
        assert!(findings(line, &kinds).is_empty(), "{line}");
    }
}

/// The kinds that more than one reader gives.
const SHARED: [PartKind; 4] = [
    ikarita_model::STATIC_FOLDER,
    ikarita_model::ROUTE_FILE,
    ikarita_model::TEMPLATE_FOLDER,
    ikarita_model::CONFIG_FOLDER,
];

/// The word of a kind is a fixed text of its reader that is safe in
/// markdown, and the kind of an app is never a folder of the other roles
/// in the committed map (09a).
#[test]
fn each_declared_kind_is_well_formed_and_declared_once() {
    let kinds = declared();
    for (at, kind) in kinds.iter().enumerate() {
        assert!(ikarita_model::Kind::from(kind).is_valid(), "{kind:?}");
        let plain = |c: char| c.is_ascii_alphanumeric() || " .-".contains(c);
        assert!(
            !kind.word.is_empty() && kind.word.chars().all(plain),
            "{kind:?}"
        );
        let reserved = ["data-store", "outside-service", "job"].contains(&kind.value);
        assert!(kind.role != Role::App || !reserved, "{kind:?}");
        assert!(
            // These are kinds of the model for each reader of a website (28a,
            // 33b).
            SHARED.contains(kind) || kinds[..at].iter().all(|other| other.value != kind.value),
            "{kind:?}"
        );
    }
}
