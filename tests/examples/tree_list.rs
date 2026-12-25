//! The list "Parts" of each example (12d, 33a): the rows are the folders
//! and files of the repository in the order of the file list of GitHub,
//! each part is in the list one time, and each row with no box has its
//! reason. The test makes the order by itself, from the names on the disk.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ikarita_core::{CoreMap, EntryKind, PartTree, Reason, Row, TreeEntry, TreeInput, tree_rows};

use ikarita_model::{LeftOutReason, Reader};

use super::harness::{map_of, snapshot};

/// One folder of the disk: its folders and its files.
#[derive(Default)]
struct Folder {
    folders: BTreeMap<String, Folder>,
    files: BTreeSet<String>,
}

/// The rows of the list of these files.
pub fn list_of(made: &CoreMap, paths: impl Iterator<Item = String>) -> PartTree {
    let entries: Vec<TreeEntry> = paths
        .map(|path| TreeEntry {
            path,
            kind: EntryKind::File,
            sign: None,
        })
        .collect();
    tree_rows(&TreeInput {
        now: made,
        before: None,
        removed: &[],
        entries: &entries,
        leaves: false,
    })
}

/// The rows of the list, against the files of `repo/`.
///
/// # Errors
///
/// The first difference.
pub fn check_list(example: &Path, made: &CoreMap) -> Result<(), String> {
    let files = snapshot(&example.join("repo")).map_err(|error| error.to_string())?;
    let mut disk = Folder::default();
    for path in files.keys() {
        let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
        let folder = folders
            .split('/')
            .filter(|name| !name.is_empty())
            .fold(&mut disk, |folder, name| {
                folder.folders.entry(name.to_owned()).or_default()
            });
        folder.files.insert(name.to_owned());
    }
    let list = list_of(made, files.into_keys());
    let mut placed = Vec::new();
    check_folder(&list, &list.rows, &disk, "", &mut placed)?;
    // Each code part has one row; only a part that is no code can be
    // outside the folder.
    let count = placed.len();
    let placed: BTreeSet<usize> = placed.into_iter().collect();
    if placed.len() != count {
        return Err("a part has two rows in the list".to_owned());
    }
    let lost = made
        .map
        .parts
        .iter()
        .enumerate()
        .find(|(at, part)| part.role.is_code() && !placed.contains(at));
    lost.map_or(Ok(()), |(_, part)| {
        Err(format!("the list has no row for the part {}", part.name))
    })
}

fn check_folder(
    list: &PartTree,
    rows: &[Row],
    disk: &Folder,
    path: &str,
    placed: &mut Vec<usize>,
) -> Result<(), String> {
    let mut found = Vec::new();
    for row in rows {
        match row {
            Row::Part(at) => placed.extend(usize::try_from(*at).ok()),
            Row::File(text) => {
                let (word, name) = parsed(list, text);
                // A reason that is the name of the file is not in the list (D758).
                let repeats = ["settings.yml", "style.css"].contains(&name);
                // The descriptions that the map itself reads.
                let is_own = path.starts_with(&ikarita_core::map_folder());
                let is_hidden = path.contains('.') || name.starts_with('.');
                if word == Some("") && !is_hidden && !repeats && !is_own {
                    return Err(format!("{path}{name} has no reason"));
                }
                found.push(name.to_owned());
            }
            Row::Folder(items) => {
                let Some(Row::File(text)) = items.first() else {
                    return Err(format!("a folder with no name in {path}"));
                };
                let (word, name) = parsed(list, text);
                found.push(name.to_owned());
                let Some(folder) = disk.folders.get(name.trim_end_matches('/')) else {
                    return Err(format!("{path}{name} is not on the disk"));
                };
                // The content of third-party folders is not in the list.
                if word == Some("third-party code") && items.len() == 1 {
                    continue;
                }
                check_folder(list, &items[1..], folder, &format!("{path}{name}"), placed)?;
            }
        }
    }
    // GitHub: the folders first, by the bytes of the name with its `/`.
    let mut expected: Vec<String> = disk.folders.keys().map(|name| format!("{name}/")).collect();
    expected.sort();
    expected.extend(disk.files.iter().cloned());
    if found == expected {
        Ok(())
    } else {
        Err(format!(
            "the list has other rows than the folder {path}:\n{found:?}\n{expected:?}"
        ))
    }
}

/// The reason and the name of the text of a row with no sign.
fn parsed<'a>(list: &'a PartTree, text: &'a str) -> (Option<&'a str>, &'a str) {
    let numbered = text.split_once('/').and_then(|(word, name)| {
        let at: usize = word.parse().ok()?;
        (!name.is_empty()).then(|| (Some(list.words[at].as_str()), name))
    });
    numbered.unwrap_or((None, text))
}

/// Each reader gives the reason of the files that it leaves out.
#[test]
fn the_readers_say_why_a_file_has_no_box() {
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    for (example, path, expected) in [
        (
            "example-shop",
            "crates/shop-admin/build.rs",
            LeftOutReason::Scripts,
        ),
        (
            "example-shop",
            "crates/shop-core/src/pricing/tests.rs",
            LeftOutReason::Tests,
        ),
        (
            "go-test-only-package",
            "ledger_test.go",
            LeftOutReason::Tests,
        ),
        (
            "php-laravel-shop",
            "public/index.php",
            LeftOutReason::Configuration,
        ),
        (
            "php-laravel-shop",
            "tests/Feature/OrderTest.php",
            LeftOutReason::Tests,
        ),
        (
            "ruby-rails-shop",
            "test/models/order_test.rb",
            LeftOutReason::Tests,
        ),
        (
            "ruby-rails-shop",
            "HomebrewFormula/shop.rb",
            LeftOutReason::Packaging,
        ),
        (
            "python-django-shop",
            "orders/tests/test_refunds.py",
            LeftOutReason::Tests,
        ),
        ("js-left-out", "src/main.test.ts", LeftOutReason::Tests),
    ] {
        let made = map_of(&examples.join(example).join("repo"), &readers).expect("a map");
        let reason = made.tree.reasons.get(path);
        assert_eq!(reason, Some(&Reason::Left(expected)), "{example}: {path}");
    }
}
