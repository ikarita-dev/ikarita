//! The pages of a map with many parts on one level (09a). A process of its
//! own makes them, so that its work is measured as the one of a map.

use std::process::Command;

use ikarita_core::{Reach, map_files};
use ikarita_model::{
    FORMAT, FactKind, Found, Map, Part, PartKind, Place, Relation, Role, StableName,
};

use super::rules::{self, FIXED, Least, ROUNDS};
use super::{measure, reference};
use crate::harness::TestRepo;

/// The map that the test `make_the_pages` makes: its parts and the
/// relations of each one, `1000,40`.
const SIZE: &str = "IKARITA_TEST_PAGES";

/// A part of the map with each optional field empty.
fn part(name: &str, kind: &PartKind, parent: Option<&str>) -> Part {
    Part {
        name: StableName::from_text(name),
        kind: kind.into(),
        role: kind.role,
        form: kind.form,
        word: kind.word.to_owned(),
        label: name.rsplit(':').next().unwrap_or(name).to_owned(),
        stations: Vec::new(),
        parent: parent.map(StableName::from_text),
        outputs: Vec::new(),
        description: None,
        facts: Vec::new(),
        tags: Vec::new(),
        entry_points: Vec::new(),
        pages: Vec::new(),
        code: Place::line("a.rs", 1),
        span: None,
        files: Vec::new(),
    }
}

/// One crate with `modules` modules on one level: module `i` uses the
/// modules `i + 1` to `i + uses`, so module 0 reaches each module.
fn large(modules: usize, uses: usize) -> Map {
    let name = |n: usize| format!("module:a::m{n:05}");
    let (app, module) = (
        PartKind::new("crate", Role::App, "crate"),
        PartKind::new("module", Role::Inside, "module"),
    );
    let mut parts = vec![part("crate:a", &app, None)];
    parts.extend((0..modules).map(|n| part(&name(n), &module, Some("crate:a"))));
    let relation = |from: usize, to: usize| Relation {
        from: StableName::from_text(&name(from)),
        to: StableName::from_text(&name(to)),
        exact: false,
        found: vec![Found {
            fact: FactKind::UseLine,
            place: Place::line("a.rs", 1),
            name: None,
        }],
    };
    let relations = (0..modules)
        .flat_map(|from| (from + 1..=from + uses).map(move |to| (from, to)))
        .filter(|(_, to)| *to < modules)
        .map(|(from, to)| relation(from, to))
        .collect();
    let mut map = Map {
        format: FORMAT,
        parts,
        relations,
        not_looked_for: Vec::new(),
        left_out: Vec::new(),
        not_read: Vec::new(),
    };
    map.sort();
    map
}

/// The command that makes the pages of a large map: this test binary with
/// one test.
fn command(modules: usize, uses: usize) -> Command {
    let mut command = Command::new(std::env::current_exe().expect("the test binary"));
    command
        .args([
            "--exact",
            "speed::pages::make_the_pages",
            "--ignored",
            "--nocapture",
        ])
        .env(SIZE, format!("{modules},{uses}"));
    command
}

fn check(stdout: &str, modules: usize) {
    // The README, `.gitattributes`, `.gitignore`, the page of the crate and of each module.
    let files = format!("{} map files", modules + 4);
    assert!(stdout.contains(&files), "{files}: {stdout}");
}

#[test]
#[ignore = "the speed test of the pages starts it"]
fn make_the_pages() {
    let Some(size) = std::env::var(SIZE).ok() else {
        return;
    };
    let (modules, uses) = size.split_once(',').expect("two numbers");
    let number = |text: &str| text.parse::<usize>().expect("a number");
    let files = map_files(
        &large(number(modules), number(uses)),
        &Reach::default(),
        "0.0.0",
    );
    println!("{} map files", files.len());
}

/// The small and the large level, the relations of each part, the most that
/// the work may grow, and the usual fixed works of the large level. A page
/// names each part that a change can reach, so on these levels the work of
/// a sound tool grows faster than the parts (5 to 8 and 4.3 to 5.5 times).
const LEVELS: [(usize, usize, usize, f64, f64); 2] =
    [(1_000, 4_000, 4, 12.0, 2.7), (250, 1_000, 40, 8.0, 1.7)];

#[test]
fn the_pages_of_a_large_level_are_not_slower() {
    let folder = TestRepo::new();
    let folder = folder.folder();
    let mut fixed = Least::NONE;
    let mut works = [(Least::NONE, Least::NONE); 2];
    for round in 1..=ROUNDS {
        for ((small, large, uses, _, _), work) in LEVELS.into_iter().zip(&mut works) {
            for _ in 0..2 {
                fixed.add(measure::run(&reference::command(folder), folder).work);
            }
            for modules in [large, small, large] {
                let run = measure::run(&command(modules, uses), folder);
                check(&run.stdout, modules);
                let least = if modules == large {
                    &mut work.1
                } else {
                    &mut work.0
                };
                least.add(run.work);
            }
        }
        let mut lines = Vec::new();
        for ((_, large, uses, growth, usual), work) in LEVELS.into_iter().zip(&works) {
            let (few, many) = (work.0.0, work.1.0);
            let name = format!("pages of {large} parts, {uses} relations each");
            lines.push(rules::line(
                &format!("{name}, growth ({few:.2} s to {many:.2} s)"),
                many / few,
                growth,
            ));
            lines.push(rules::line(
                &format!("{name}, of their usual fixed works ({:.2} s)", fixed.0),
                many / fixed.0 / usual,
                FIXED,
            ));
        }
        measure::report(round, &lines);
        if lines.iter().all(|line| !line.over) {
            return;
        }
    }
    panic!("the pages are slower: see the lines OVER");
}
