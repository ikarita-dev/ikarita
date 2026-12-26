//! The map of a small and of a large tree of each language.

use super::measure;
use super::rules::{self, LARGE, Least, ROUNDS, SMALL, Work};
use super::{compiled, components, javascript, php, python, reference, ruby};
use crate::harness::TestRepo;

/// How a tree is written, how its map is checked, and its usual share: the
/// work of the language divided by the work of the others.
struct Language {
    name: &'static str,
    usual: f64,
    write: fn(&TestRepo, usize),
    check: fn(&str, usize),
}

const fn language(
    name: &'static str,
    usual: f64,
    write: fn(&TestRepo, usize),
    check: fn(&str, usize),
) -> Language {
    Language {
        name,
        usual,
        write,
        check,
    }
}

/// A test that finds no fault but a new share after a change that is
/// intended gets a new number here, with the reason in the commit. The number
/// is the middle of the computers and the runners of CI, not of one of them:
/// Python takes 1.4 times more of the work on an Intel Mac than on Apple
/// silicon. The PHP reader finds the tables that each method reads and writes
/// since 0.1.0-alpha.29 (D850), about 1.2 times its work before. The Ruby
/// reader follows each route of Rails to the files that it can use (D957),
/// 1.25 times its work before.
const LANGUAGES: [Language; 9] = [
    language("Rust", 0.080, compiled::write_rust, compiled::check_rust),
    language("Go", 0.219, compiled::write_go, compiled::check_go),
    language(
        "JavaScript",
        0.066,
        javascript::write_imports,
        javascript::check_imports,
    ),
    language(
        "JavaScript with packages",
        0.046,
        javascript::write_packages,
        javascript::check_packages,
    ),
    language(
        "JavaScript with addresses",
        0.137,
        javascript::write_addresses,
        javascript::check_addresses,
    ),
    language("components", 0.079, components::write, components::check),
    language("Ruby", 0.200, ruby::write, ruby::check),
    language("PHP", 0.310, php::write, php::check),
    language("Python", 0.195, python::write, python::check),
];

/// The usual number of fixed works in the work of all languages.
const USUAL: f64 = 19.0;

fn tree(language: &Language, files: usize) -> TestRepo {
    let repo = TestRepo::new();
    (language.write)(&repo, files);
    repo.commit_all();
    repo
}

#[test]
fn the_map_of_each_language_is_not_slower() {
    // The trees are written at the same time; nothing is measured yet.
    let writing = measure::alone();
    let trees: Vec<(TestRepo, TestRepo)> = std::thread::scope(|scope| {
        let threads: Vec<_> = LANGUAGES
            .iter()
            .map(|language| scope.spawn(|| (tree(language, SMALL), tree(language, LARGE))))
            .collect();
        threads
            .into_iter()
            .map(|thread| thread.join().expect("the trees"))
            .collect()
    });
    drop(writing);
    let mut works = LANGUAGES.each_ref().map(|language| Work {
        name: language.name,
        usual: language.usual,
        small: Least::NONE,
        large: Least::NONE,
    });
    let mut fixed = Least::NONE;
    let outputs = TestRepo::new();
    let folder = outputs.folder();
    let map = |repo: &TestRepo| {
        let mut command = repo.command(&["map", "--json", "--dry-run"]);
        // Go keeps an index of the packages: a second run is faster.
        command.env("GODEBUG", "goindex=0");
        measure::run(&command, folder)
    };
    // Each round measures each language, also after a finding: the least of
    // one language is only comparable with others of as many runs.
    for round in 1..=ROUNDS {
        for (at, (small, large)) in trees.iter().enumerate() {
            if at % 3 == 0 {
                fixed.add(measure::run(&reference::command(folder), folder).work);
            }
            for (repo, files) in [(large, LARGE), (small, SMALL), (large, LARGE)] {
                let run = map(repo);
                let work = &mut works[at];
                let least = if files == LARGE {
                    &mut work.large
                } else {
                    &mut work.small
                };
                least.add(run.work);
                (LANGUAGES[at].check)(&run.stdout, files);
            }
        }
        let lines = rules::languages(&works, fixed, USUAL);
        measure::report(round, &lines);
        if lines.iter().all(|line| !line.over) {
            return;
        }
    }
    panic!("the map is slower: see the lines OVER in round {ROUNDS}");
}
