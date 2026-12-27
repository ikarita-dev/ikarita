//! The kept replies of the parse children through the commands (03e, "The
//! kept replies"; D1104): the map is the same with none, with all, with bad
//! ones and with the ones of somebody else.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

use super::harness::TestRepo;

/// The code files of each language have more than 256 000 bytes.
const FILES: usize = 60;

fn text(language: &str, number: usize) -> String {
    let next = (number + 1) % FILES;
    let mut text = match language {
        "ts" => format!("// The file {number}.\nimport {{ a }} from \"./f{next}\";\n"),
        "py" => format!("\"\"\"The file {number}.\"\"\"\nfrom app import f{next}\n"),
        "rb" => format!("# The file {number}.\nrequire_relative \"f{next}\"\n"),
        "php" => format!("<?php\n// The file {number}.\nrequire 'f{next}.php';\n"),
        _ => format!("//! The file {number}.\nuse crate::f{next}::a0;\n"),
    };
    for line in 0..110 {
        let _ = match language {
            "ts" => writeln!(
                text,
                "export function a{line}(b: string) {{ return b + {line}; }}"
            ),
            "py" => writeln!(
                text,
                "def a{line}(b):\n    return b + {line} + {number} + 1000000"
            ),
            "rb" => writeln!(
                text,
                "def a{line}(b)\n  b + {line} + {number} + 100000000\nend"
            ),
            "php" => writeln!(
                text,
                "function f{number}a{line}($b) {{ return $b + {line}; }}"
            ),
            _ => writeln!(
                text,
                "pub fn a{line}(b: u64) -> u64 {{ b + {line} + 1000 }}"
            ),
        };
    }
    text
}

fn path(language: &str, number: usize) -> String {
    let folder = match language {
        "ts" => "web/src/f",
        "py" => "py/app/f",
        "rb" => "rb/lib/f",
        "php" => "php/src/f",
        _ => "rs/src/f",
    };
    format!("{folder}{number}.{language}")
}

fn repo() -> TestRepo {
    let repo = TestRepo::new();
    repo.write("web/package.json", r#"{ "name": "web" }"#);
    repo.write(
        "py/pyproject.toml",
        "[project]\nname = \"app\"\nversion = \"1\"\n",
    );
    repo.write("py/app/__init__.py", "");
    repo.write("rb/Gemfile", "source \"https://rubygems.org\"\n");
    repo.write("php/composer.json", r#"{ "name": "shop/app" }"#);
    repo.write(
        "rs/Cargo.toml",
        "[package]\nname = \"rs\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    let modules: String = (0..FILES).map(|at| format!("pub mod f{at};\n")).collect();
    repo.write("rs/src/lib.rs", &modules);
    for language in ["ts", "py", "rb", "php", "rs"] {
        for number in 0..FILES {
            repo.write(&path(language, number), &text(language, number));
        }
    }
    repo.commit_all();
    repo
}

fn map(repo: &TestRepo) -> String {
    let ran = repo.run(&["map", "--dry-run", "--json"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    ran.stdout
}

fn folder(repo: &TestRepo) -> PathBuf {
    repo.root.join(".git/ikarita/replies")
}

/// Each kept file, with the time of its last write.
fn kept(repo: &TestRepo) -> BTreeMap<PathBuf, SystemTime> {
    let mut found = BTreeMap::new();
    for program in fs::read_dir(folder(repo)).into_iter().flatten().flatten() {
        for file in fs::read_dir(program.path()).expect("a folder").flatten() {
            let time = file.metadata().and_then(|meta| meta.modified());
            found.insert(file.path(), time.expect("a time"));
        }
    }
    found
}

/// How many kept files the second list has with another time.
fn written(before: &BTreeMap<PathBuf, SystemTime>, now: &BTreeMap<PathBuf, SystemTime>) -> usize {
    let other = |(path, time): &(&PathBuf, &SystemTime)| before.get(*path) != Some(*time);
    now.iter().filter(other).count()
}

#[test]
fn a_run_parses_only_the_files_that_changed() {
    let repo = repo();
    let first = map(&repo);
    let all = kept(&repo);
    let names = |language: &str| {
        let start = format!("{language}-");
        let name = |path: &PathBuf| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        };
        let names = all.keys().filter_map(name);
        names.filter(|name| name.starts_with(&start)).count()
    };
    for reader in ["js", "python", "ruby", "php", "rust"] {
        assert!(names(reader) > 0, "{reader}: {all:?}");
    }
    // No child had work: a new reply writes its file.
    assert_eq!(map(&repo), first);
    assert_eq!(written(&all, &kept(&repo)), 0);
    // One changed file of each language, and one new one.
    for language in ["ts", "py", "rb", "php", "rs"] {
        let changed = text(language, 7).replace("The file 7", "The changed file 7");
        repo.write(&path(language, 7), &changed);
    }
    let second = map(&repo);
    assert_ne!(second, first);
    let now = kept(&repo);
    let count = written(&all, &now);
    assert!((5..=10).contains(&count), "{count}");
    fs::remove_dir_all(folder(&repo)).expect("a delete");
    assert_eq!(map(&repo), second);
    // The first content is still there next to the new one.
    let all = kept(&repo);
    for language in ["ts", "py", "rb", "php", "rs"] {
        repo.write(&path(language, 7), &text(language, 7));
    }
    assert_eq!(map(&repo), first);
    let back = kept(&repo);
    repo.write(
        &path("ts", 7),
        &text("ts", 7).replace("file 7", "changed file 7"),
    );
    map(&repo);
    assert_eq!(written(&back, &kept(&repo)), 0);
    assert_eq!(back.len(), all.len());
}

#[test]
fn a_bad_kept_file_never_changes_the_map() {
    let repo = repo();
    let first = map(&repo);
    let good: Vec<(PathBuf, Vec<u8>)> = kept(&repo)
        .into_keys()
        .map(|path| (path.clone(), fs::read(path).expect("a kept file")))
        .collect();
    type Change<'a> = &'a dyn Fn(usize, &[u8]) -> Vec<u8>;
    let changes: [Change; 5] = [
        &|_, bytes| bytes[..bytes.len() / 2].to_vec(),
        &|_, _| Vec::new(),
        &|_, bytes| bytes[65..].to_vec(),
        &|at, bytes| {
            let mut other = bytes.to_vec();
            let place = at * 97 % other.len();
            other[place] ^= 1;
            other
        },
        // The file of another shard, with its own code.
        &|at, _| good[(at + 1) % good.len()].1.clone(),
    ];
    for (number, change) in changes.iter().enumerate() {
        for (at, (path, bytes)) in good.iter().enumerate() {
            fs::write(path, change(at, bytes)).expect("a file");
        }
        let before = kept(&repo);
        assert_eq!(map(&repo), first, "{number}");
        assert_eq!(written(&before, &kept(&repo)), good.len(), "{number}");
    }
    // Another user, for whom the files are the ones of somebody else.
    let home = repo.folder().join("home");
    for secret in ["Library/Caches/ikarita/secret", ".cache/ikarita/secret"] {
        let _ = fs::remove_file(home.join(secret));
    }
    let before = kept(&repo);
    assert_eq!(map(&repo), first);
    assert_eq!(written(&before, &kept(&repo)), good.len());
}

#[test]
fn a_small_repository_keeps_no_reply() {
    let repo = TestRepo::with_example("rust-module-files");
    map(&repo);
    assert!(!repo.root.join(".git/ikarita").exists());
}

#[test]
fn two_runs_at_once_and_a_folder_that_cannot_be_written() {
    use std::os::unix::fs::PermissionsExt as _;
    let repo = repo();
    let maps: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..3).map(|_| scope.spawn(|| map(&repo))).collect();
        runs.into_iter()
            .map(|run| run.join().expect("a run"))
            .collect()
    });
    assert!(maps.iter().all(|other| *other == maps[0]));
    let names = |names: Vec<PathBuf>| names.iter().all(|name| name.extension().is_none());
    assert!(names(kept(&repo).into_keys().collect()));
    assert_eq!(map(&repo), maps[0]);
    fs::remove_dir_all(repo.root.join(".git/ikarita")).expect("a delete");
    let mode = |mode| fs::set_permissions(repo.root.join(".git"), fs::Permissions::from_mode(mode));
    mode(0o555).expect("a mode");
    let made = map(&repo);
    mode(0o755).expect("a mode");
    assert_eq!(made, maps[0]);
}
