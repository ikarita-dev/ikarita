//! The join of a job (21c, "The tests"): `main` in the tree, `main` as
//! build output, one and two owners of the handler, and no part.

use ikarita_model::{
    EntryPoint, Facts, Folder, Interface, PartFact, PartKind, Place, ReaderId, Role, RunsFact,
    StableName,
};

use super::{NO_CODE, runs_uses};
use crate::run::ReaderFacts;

const APP: PartKind = PartKind::new("app", Role::App, "app");
const INSIDE: PartKind = PartKind::new("file", Role::Inside, "file");
const JOB: PartKind = PartKind::new("cron-trigger", Role::Job, "cron trigger");

fn part(kind: &PartKind, name: &str, parent: Option<&str>) -> PartFact {
    let mut part = PartFact::new(StableName::from_text(name), kind, name, Place::file("a"));
    part.parent = parent.map(StableName::from_text);
    part
}

fn app(name: &str, folder: &str) -> PartFact {
    let mut app = part(&APP, name, None);
    app.folder = Some(Folder::new(folder).expect("a folder"));
    app
}

fn handler(mut part: PartFact, label: &str) -> PartFact {
    part.entry_points.push(EntryPoint {
        page: None,
        interface: Interface::Worker,
        label: label.to_owned(),
        pattern: "worker-event".to_owned(),
        place: Place::line("a", 3),
    });
    part
}

/// The `runs` uses of one job of `main` and `scheduled`, as `job -> to`,
/// or the entry.
fn join(main: &str, parts: Vec<PartFact>, files: &[&str]) -> Vec<String> {
    let jobs = Facts {
        parts: vec![part(&JOB, "cron-trigger:jobs", None)],
        runs: vec![RunsFact {
            job: StableName::from_text("cron-trigger:jobs"),
            main: main.to_owned(),
            handler: "scheduled".to_owned(),
            place: Place::line("wrangler.toml", 5),
        }],
        ..Facts::default()
    };
    let all = [
        ReaderFacts {
            reader: ReaderId::Js,
            facts: Facts {
                parts,
                ..Facts::default()
            },
        },
        ReaderFacts {
            reader: ReaderId::Wrangler,
            facts: jobs,
        },
    ];
    let files: Vec<String> = files.iter().map(|f| (*f).to_owned()).collect();
    let (uses, entries) = runs_uses(&all, &files);
    uses.iter()
        .map(|u| format!("{} -> {} {} {:?}", u.from, u.to, u.fact, u.name))
        .chain(entries.iter().map(|e| e.text.clone()))
        .collect()
}

#[test]
fn main_in_the_tree_runs_the_file_with_the_handler() {
    let mut file = handler(
        part(&INSIDE, "file:src/index.ts", Some("app:.")),
        "scheduled",
    );
    file.own_files.push("src/index.ts".to_owned());
    let found = join(
        "src/index.ts",
        vec![app("app:.", "."), file],
        &["src/index.ts"],
    );
    assert_eq!(
        found,
        ["cron-trigger:jobs -> file:src/index.ts runs Some(\"scheduled\")"]
    );
}

#[test]
fn main_as_build_output_runs_the_one_part_of_its_app_with_the_handler() {
    let api = app("app:crates/api", "crates/api");
    let module = handler(
        part(&INSIDE, "file:crates/api/a", Some("app:crates/api")),
        "scheduled",
    );
    let found = join(
        "crates/api/build/worker/shim.mjs",
        vec![api.clone(), module],
        &[],
    );
    assert_eq!(
        found,
        ["cron-trigger:jobs -> file:crates/api/a runs Some(\"scheduled\")"]
    );
    // The crate itself holds the handler.
    let found = join(
        "crates/api/build/worker/shim.mjs",
        vec![handler(api.clone(), "scheduled")],
        &[],
    );
    assert_eq!(
        found,
        ["cron-trigger:jobs -> app:crates/api runs Some(\"scheduled\")"]
    );
    // Two owners of the handler, or none: the App.
    let two = vec![
        api.clone(),
        handler(
            part(&INSIDE, "file:crates/api/a", Some("app:crates/api")),
            "scheduled",
        ),
        handler(
            part(&INSIDE, "file:crates/api/b", Some("app:crates/api")),
            "scheduled",
        ),
    ];
    for parts in [two, vec![handler(api, "queue")]] {
        assert_eq!(
            join("crates/api/build/worker/shim.mjs", parts, &[]),
            ["cron-trigger:jobs -> app:crates/api runs Some(\"scheduled\")"]
        );
    }
}

#[test]
fn a_main_with_no_part_gives_the_entry() {
    assert_eq!(
        join("workers/a/index.js", vec![app("app:web", "web")], &[]),
        [NO_CODE]
    );
}
