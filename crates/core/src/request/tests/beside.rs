//! One picture for the repository and its App in the root folder (D1085).

use ikarita_model::{FactKind, Map, Output, Part, Role, StableName};

use super::changed::core;
use super::maps::{cake, uses};
use crate::build::CoreMap;
use crate::change::{Mark, made_levels, page_change, view_levels};
use crate::levels::{Band, Level};
use crate::places::checks::problems;
use crate::places::places;
use crate::tests::name;

const APP: &str = "php-app:.";
const WORKER: &str = "js-app:workers/mail";

/// A part of the first level, made from the App.
fn beside(map: &Map, own: &str, role: Role, word: &str) -> Part {
    let mut part = map.parts.iter().find(|part| part.name == name(APP));
    let mut part = part.take().expect("the App").clone();
    part.name = name(own);
    own.split(':')
        .next_back()
        .unwrap_or(own)
        .clone_into(&mut part.label);
    part.role = role;
    word.clone_into(&mut part.word);
    part.outputs = Vec::new();
    part.stations.clear();
    part.facts.clear();
    part.entry_points.clear();
    part
}

/// The shop with a Worker that a job runs and that asks a service, and with
/// this many libraries and jobs of the shop itself.
fn shop(libraries: usize, jobs: usize) -> CoreMap {
    let mut map = cake(3);
    let mut parts = vec![
        beside(&map, WORKER, Role::App, "Worker"),
        beside(&map, "cron-trigger:mail", Role::Job, "cron trigger"),
        beside(&map, "service:resend", Role::Outside, "email service"),
    ];
    let mut relations = vec![
        uses("cron-trigger:mail", WORKER, FactKind::Import, None),
        uses(WORKER, "service:resend", FactKind::Import, None),
    ];
    for at in 0..libraries {
        let mut part = beside(
            &map,
            &format!("js-app:packages/p{at}"),
            Role::App,
            "library",
        );
        part.outputs = vec![Output::Library];
        relations.push(uses(WORKER, part.name.as_str(), FactKind::Import, None));
        parts.push(part);
    }
    for at in 0..jobs {
        let part = beside(
            &map,
            &format!("cron-trigger:t{at}"),
            Role::Job,
            "cron trigger",
        );
        relations.push(uses(part.name.as_str(), APP, FactKind::Import, None));
        parts.push(part);
    }
    map.parts.extend(parts);
    map.relations.extend(relations);
    map.sort();
    let mut core = core(map, &[]);
    for (part, folder) in [(APP, "."), (WORKER, "workers/mail")] {
        core.tree.folders.insert(name(part), folder.to_owned());
    }
    core
}

fn home(core: &CoreMap) -> Level {
    let mut levels = made_levels(core, None).into_iter();
    levels
        .find(|level| level.open == Some(name(APP)))
        .expect("the level of the App")
}

fn band(level: &Level, part: &str) -> Option<Band> {
    let found = level.boxes.iter().find(|item| item.part == name(part));
    found.map(|item| item.band)
}

#[test]
fn the_picture_of_the_app_has_each_box_of_the_first_level() {
    // The libraries, the jobs, then the number of the boxes of each.
    for (libraries, jobs, drawn_libraries, drawn_jobs) in [
        (0, 0, 0, 1),
        (2, 2, 2, 3),
        // With the Worker, more than six: only the Worker has a full box.
        (6, 0, 0, 1),
        (0, 12, 0, 6),
    ] {
        let core = shop(libraries, jobs);
        let level = home(&core);
        let case = format!("{libraries} libraries, {jobs} jobs");
        assert_eq!(band(&level, WORKER), Some(Band::Beside), "{case}");
        assert!(band(&level, "service:resend").is_some(), "{case}");
        let count = |start: &str| {
            let boxes = level.boxes.iter();
            boxes
                .filter(|item| item.part.as_str().starts_with(start))
                .count()
        };
        assert_eq!(count("js-app:packages/"), drawn_libraries, "{case}");
        assert_eq!(count("cron-trigger:"), drawn_jobs, "{case}");
        assert_eq!(level.more_outside.count, 1 + jobs - drawn_jobs, "{case}");
        // The repository and the App are one step.
        assert!(level.path.is_empty(), "{case}");
        let placed = places(&level.page_picture(&core.map, "shop"));
        assert_eq!(problems(&placed), Vec::<String>::new(), "{case}");
    }
}

#[test]
fn the_lines_of_the_other_apps_are_in_the_picture() {
    let level = home(&shop(1, 1));
    let looks = &level.request.as_ref().expect("a request").lines;
    let word = |from: &str, to: &str| {
        let mut lines = level.lines.iter().zip(looks);
        let found = lines.find(|(line, _)| line.from == name(from) && line.to == name(to));
        let (_, look) = found.unwrap_or_else(|| panic!("no line {from} -> {to}"));
        assert!(!look.quiet, "{from} -> {to}");
        look.word.clone()
    };
    let mails = Some("sends e-mails".to_owned());
    assert_eq!(word(WORKER, "service:resend"), mails);
    assert_eq!(word("cron-trigger:mail", WORKER), None);
    assert_eq!(word(WORKER, "js-app:packages/p0"), None);
    // The job runs the App: its line goes to the frame.
    assert_eq!(word("cron-trigger:t0", APP), None);
}

#[test]
fn a_change_of_another_app_has_its_mark_in_the_first_picture() {
    let (now, mut before) = (shop(0, 0), shop(0, 0));
    before.map.parts.retain(|part| part.name != name(WORKER));
    let is_worker = |own: &StableName| *own == name(WORKER);
    let relations = &mut before.map.relations;
    relations.retain(|own| !is_worker(&own.from) && !is_worker(&own.to));
    before.contents.retain(|own| own.part != name(WORKER));
    let change = page_change(&now, &before);
    let mut levels = change.levels.iter();
    let level = levels.find(|level| level.open == Some(name(APP)));
    let level = level.expect("the change of the picture");
    let mark = level.boxes.iter().find(|own| own.part == name(WORKER));
    assert_eq!(mark.map(|own| own.mark), Some(Mark::New));
    assert_eq!(level.counts.new, 1);
}

#[test]
fn an_app_that_is_not_in_the_root_folder_keeps_two_pictures() {
    let mut core = shop(1, 0);
    core.tree.folders.insert(name(APP), "web".to_owned());
    let level = home(&core);
    assert_eq!(level.path, [name(APP)]);
    assert_eq!(band(&level, WORKER), None);
}

/// A job that is only in the list says its change on the picture (33i).
#[test]
fn a_changed_job_that_has_no_box_is_counted_on_the_picture_of_the_view_change() {
    let now = shop(0, 12);
    // The picture of the view Change when these jobs are new.
    let change = |new: &[&str]| {
        let mut before = shop(0, 12);
        let is_new = |own: &StableName| new.iter().any(|job| *own == name(job));
        before.map.parts.retain(|part| !is_new(&part.name));
        before.map.relations.retain(|own| !is_new(&own.from));
        let mut levels = view_levels(&now, Some(&before), &[]).into_iter();
        let level = levels.find(|level| level.open == Some(name(APP)));
        level.and_then(|level| level.in_change)
    };
    assert!(change(&[]).is_none());
    // One new job takes the place of one with no change.
    let one = change(&["cron-trigger:t9"]).expect("a picture of the change");
    assert!(band(&one, "cron-trigger:t9").is_some());
    assert_eq!((one.more_outside.count, one.more_outside.changed), (7, 0));
    let jobs: Vec<String> = (0..10).map(|at| format!("cron-trigger:t{at}")).collect();
    let jobs: Vec<&str> = jobs.iter().map(String::as_str).collect();
    let many = change(&jobs).expect("a picture of the change");
    assert_eq!((many.more_outside.count, many.more_outside.changed), (7, 4));
}
