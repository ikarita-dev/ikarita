//! The harness of the examples, with an example in a temporary folder and
//! readers that are stand-ins.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use ikarita_model::{
    CommandRunner, Facts, Folder, Kind, Output, PartFact, Place, Program, Reader, ReaderError,
    ReaderId, StableName, Tree,
};

use super::{Run, Update, check_example, check_folder, difference};

/// A temporary folder, deleted at the end of the test.
struct Temporary(PathBuf);

impl Temporary {
    fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "harness-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&path).expect("a temporary folder");
        Temporary(path)
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Writes the file and its folders.
fn put(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("a folder")).expect("the folders");
    fs::write(path, text).expect("the file");
}

/// A stand-in Rust reader: one crate for the `Cargo.toml` at the root.
/// It can also change a file of the tree, give different facts at each
/// run, or ask the runner for `cargo metadata` of the root.
#[derive(Default)]
struct OneCrate {
    writes: bool,
    changes: bool,
    asks_cargo: bool,
    runs: AtomicUsize,
}

impl Reader for OneCrate {
    fn id(&self) -> ReaderId {
        ReaderId::Rust
    }

    fn recognises(&self, files: &[String]) -> bool {
        files.iter().any(|file| file == "Cargo.toml")
    }

    fn read(&self, tree: &Tree, runner: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let run = self.runs.fetch_add(1, Ordering::SeqCst);
        if self.asks_cargo {
            let args = [
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--offline",
            ];
            let output = runner
                .run(Program::Cargo, &args, &Folder::root())
                .map_err(|error| ReaderError::Internal {
                    message: format!("{error:?}"),
                })?;
            if !output.success || !String::from_utf8_lossy(&output.stdout).contains("\"one\"") {
                return Err(ReaderError::Internal {
                    message: String::from_utf8_lossy(&output.stderr).into_owned(),
                });
            }
        }
        if self.writes {
            put(&tree.root.join("Cargo.toml"), &format!("run {run}\n"));
        }
        let label = if self.changes && run > 0 {
            "two"
        } else {
            "one"
        };
        let mut part = PartFact::new(
            StableName::from_text(&format!("crate:{label}")),
            Kind::Crate,
            label,
            Place::file("Cargo.toml"),
        );
        part.outputs = vec![Output::Library];
        part.folder = Some(Folder::root());
        part.own_files = vec!["Cargo.toml".to_owned()];
        Ok(Facts {
            parts: vec![part],
            ..Facts::default()
        })
    }
}

/// An example with one file in `repo/`.
fn example(file: &str) -> (Temporary, PathBuf) {
    let temporary = Temporary::new();
    let example = temporary.0.join("one");
    put(&example.join("repo").join(file), "[package]\n");
    (temporary, example)
}

fn check(example: &Path, reader: &OneCrate, update: Update) -> Result<(), String> {
    let readers: [&dyn Reader; 1] = [reader];
    check_example(
        example,
        &Run {
            readers: &readers,
            update,
        },
    )
}

#[test]
fn an_expected_file_that_does_not_exist_is_not_compared() {
    let (_temporary, example) = example("Cargo.toml");
    assert_eq!(check(&example, &OneCrate::default(), Update::No), Ok(()));
    assert!(!example.join("expected").exists(), "the test wrote nothing");
}

#[test]
fn the_update_writes_the_map_data_and_then_it_is_compared() {
    let (_temporary, example) = example("Cargo.toml");
    assert_eq!(check(&example, &OneCrate::default(), Update::New), Ok(()));
    let map = example.join("expected/map.json");
    let text = fs::read_to_string(&map).expect("map.json was written");
    assert!(text.contains("\"crate:one\""), "{text}");
    assert_eq!(check(&example, &OneCrate::default(), Update::No), Ok(()));

    put(&map, &text.replace("\"one\"", "\"other\""));
    let failure = check(&example, &OneCrate::default(), Update::No).expect_err("a difference");
    assert!(
        failure.starts_with("example one: expected/map.json is different"),
        "{failure}"
    );
    assert!(
        failure.contains("- ") && failure.contains("+ "),
        "{failure}"
    );
    assert!(failure.contains("\"other\""), "{failure}");
}

#[test]
fn an_error_example_is_compared_with_error_txt() {
    let (_temporary, example) = example("main.c");
    let failure = check(&example, &OneCrate::default(), Update::No).expect_err("no error.txt");
    assert!(
        failure.contains("expected/error.txt does not exist"),
        "{failure}"
    );

    assert_eq!(check(&example, &OneCrate::default(), Update::New), Ok(()));
    let text = fs::read_to_string(example.join("expected/error.txt")).expect("error.txt");
    let expected = format!(
        "{}: found no Cargo.toml, go.mod or Wrangler file in this repository, outside the folders that {} skips (testdata, node_modules, target, vendor, and names that start with \".\"). {} v0 maps Rust and Go code.\n",
        ikarita_model::NAME,
        ikarita_model::NAME,
        ikarita_model::NAME
    );
    assert_eq!(text, expected);
    assert_eq!(check(&example, &OneCrate::default(), Update::No), Ok(()));

    put(&example.join("expected/map.json"), "{}\n");
    let failure = check(&example, &OneCrate::default(), Update::No).expect_err("a map.json");
    assert!(
        failure.contains("expected/map.json exists, but the run stopped"),
        "{failure}"
    );
}

#[test]
fn an_example_whose_run_makes_a_map_has_no_error_txt() {
    let (_temporary, example) = example("Cargo.toml");
    put(&example.join("expected/error.txt"), "an error\n");
    let failure = check(&example, &OneCrate::default(), Update::No).expect_err("an error.txt");
    assert!(failure.contains("expected/error.txt exists"), "{failure}");
}

#[test]
fn a_change_in_repo_fails() {
    let (_temporary, example) = example("Cargo.toml");
    let reader = OneCrate {
        writes: true,
        ..OneCrate::default()
    };
    let failure = check(&example, &reader, Update::No).expect_err("a change");
    assert!(failure.contains("a file in repo/ changed"), "{failure}");
}

#[test]
fn a_second_run_with_different_bytes_fails() {
    let (_temporary, example) = example("Cargo.toml");
    let reader = OneCrate {
        changes: true,
        ..OneCrate::default()
    };
    let failure = check(&example, &reader, Update::No).expect_err("different runs");
    assert!(
        failure.contains("the second run gave different bytes"),
        "{failure}"
    );
}

#[test]
fn each_example_of_a_folder_is_checked_in_order() {
    let temporary = Temporary::new();
    for name in ["b-error", "a-error"] {
        put(&temporary.0.join(name).join("repo/main.c"), "int main;\n");
    }
    put(&temporary.0.join("c-map/repo/Cargo.toml"), "[package]\n");
    let reader = OneCrate::default();
    let readers: [&dyn Reader; 1] = [&reader];
    let run = Run {
        readers: &readers,
        update: Update::No,
    };
    let failures = check_folder(&temporary.0, &run);
    assert_eq!(failures.len(), 2);
    assert!(failures[0].starts_with("example a-error:"), "{failures:?}");
    assert!(failures[1].starts_with("example b-error:"), "{failures:?}");
}

#[test]
fn a_folder_of_examples_that_exists_must_hold_an_example() {
    let temporary = Temporary::new();
    let reader = OneCrate::default();
    let readers: [&dyn Reader; 1] = [&reader];
    let run = Run {
        readers: &readers,
        update: Update::No,
    };
    assert!(check_folder(&temporary.0.join("none"), &run).is_empty());
    let failures = check_folder(&temporary.0, &run);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].contains("has no example"), "{failures:?}");
}

#[test]
fn update_1_rewrites_only_the_expected_files_that_exist() {
    let (_temporary, example) = example("Cargo.toml");
    assert_eq!(
        check(&example, &OneCrate::default(), Update::Existing),
        Ok(())
    );
    assert!(!example.join("expected").exists(), "no new expected file");

    put(&example.join("expected/map.json"), "old\n");
    assert_eq!(
        check(&example, &OneCrate::default(), Update::Existing),
        Ok(())
    );
    let text = fs::read_to_string(example.join("expected/map.json")).expect("map.json");
    assert!(text.contains("\"crate:one\""), "{text}");

    let (_temporary, stops) = self::example("main.c");
    let failure = check(&stops, &OneCrate::default(), Update::Existing).expect_err("no error.txt");
    assert!(
        failure.contains("expected/error.txt does not exist"),
        "{failure}"
    );
}

#[test]
fn update_1_follows_a_change_from_a_map_to_an_error_and_back() {
    let (_temporary, example) = example("Cargo.toml");
    put(&example.join("expected/error.txt"), "an old error\n");
    assert_eq!(
        check(&example, &OneCrate::default(), Update::Existing),
        Ok(())
    );
    assert!(!example.join("expected/error.txt").exists());
    assert!(example.join("expected/map.json").exists());

    fs::remove_file(example.join("repo/Cargo.toml")).expect("the removal");
    put(&example.join("repo/main.c"), "int main;\n");
    assert_eq!(
        check(&example, &OneCrate::default(), Update::Existing),
        Ok(())
    );
    assert!(!example.join("expected/map.json").exists());
    assert!(example.join("expected/error.txt").exists());
    assert_eq!(check(&example, &OneCrate::default(), Update::No), Ok(()));
}

#[test]
fn the_runs_use_the_command_runner_of_ikarita_exec_in_repo() {
    let (_temporary, example) = example("src/lib.rs");
    put(
        &example.join("repo/Cargo.toml"),
        "[package]\nname = \"one\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    let reader = OneCrate {
        asks_cargo: true,
        ..OneCrate::default()
    };
    assert_eq!(check(&example, &reader, Update::No), Ok(()));
    assert_eq!(reader.runs.load(Ordering::SeqCst), 2, "two runs");
}

#[test]
fn the_update_mode_comes_from_the_variable() {
    assert_eq!(Update::from_variable(None), Update::No);
    assert_eq!(Update::from_variable(Some("1")), Update::Existing);
    assert_eq!(Update::from_variable(Some("new")), Update::New);
    assert_eq!(Update::from_variable(Some("0")), Update::No);
}

#[test]
fn the_difference_shows_the_different_lines_with_their_numbers() {
    assert_eq!(difference("a\nb\nc\n", "a\nx\nc\n"), "2 - b\n2 + x\n");
    assert_eq!(difference("a\n", "a\nb\n"), "2 - \n2 + b\n3 + \n");
}
