//! The pictures of the folders of a Django app (33i, "Python"): the file of
//! the routes, the views and their tables, and the schedules that start work.

use std::path::Path;

use ikarita::snapshot::Views;
use ikarita_model::Reader;

use super::harness::map_of;
use super::request_rust::{head, of, pictures, rows};

const CLINIC: &str = "python-folder:clinic";
const BILLS: &str = "python-folder:clinic/bills";
const VIEWS: &str = "python-file:clinic/bills/views.py";

#[test]
fn a_request_goes_from_the_file_of_the_routes_to_the_views() {
    let all = pictures("python-request-inside");
    let (level, places) = of(&all, BILLS);
    assert_eq!(head(places), "Django app bills · 3 URLs · 6 inside");
    let request = level.request.as_ref().expect("the rows");
    let own = rows(&request.items);
    assert_eq!(own[0], "urls.py | 3 URLs in 1 file");
    assert_eq!(
        own[1],
        "views.py | /bills/all/ +2 · reads and writes 2 tables"
    );
    // Django includes this list by its name in a text: the line is not exact.
    let into = places.lines.iter().filter(|line| line.to.as_str() == VIEWS);
    let words: Vec<_> = into.filter_map(|line| line.word.as_ref()).collect();
    assert!(words.iter().any(|word| word.text == "runs"), "{words:?}");
}

#[test]
fn a_few_schedules_are_at_the_left_below_the_way_in() {
    let all = pictures("python-request-inside");
    let (level, places) = of(&all, BILLS);
    let inside = level.request.as_ref().and_then(|own| own.inside.as_ref());
    let left = rows(&inside.expect("the sides").left);
    assert_eq!(
        left,
        [
            "clinic/urls.py | 7 URLs in 2 files",
            "check-payments | Celery schedule",
            "drop-draft-bills | Celery schedule",
            "send-open-bills | Celery schedule",
        ]
    );
    assert!(places.groups.is_empty());
}

#[test]
fn many_schedules_are_one_frame_with_one_line_to_the_folder() {
    let all = pictures("python-request-inside");
    let (level, places) = of(&all, CLINIC);
    let texts: Vec<&str> = places.groups.iter().map(|own| own.text.as_str()).collect();
    assert_eq!(texts, ["Celery schedules · 7 start work here"]);
    let more = |places: &ikarita_core::LevelPlaces| {
        let rows = places.rows.iter().filter(|row| row.more);
        rows.map(|row| row.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(more(places), ["+2 more"]);
    let shown = places.lines.iter().filter(|line| !line.quiet);
    let from = shown.filter(|line| line.word.as_ref().is_some_and(|own| own.text == "starts"));
    let ends: Vec<&str> = from.map(|line| line.to.as_str()).collect();
    assert_eq!(ends, [CLINIC]);
    // `+2 more` shows each of them.
    let full = level.in_full.as_ref().expect("the picture with all");
    let inside = full.request.as_ref().and_then(|own| own.inside.as_ref());
    let left = &inside.expect("the sides").left;
    assert_eq!(left.iter().map(|own| own.items.len()).max(), Some(7));
}

#[test]
fn a_schedule_that_is_gone_has_one_line_beside_the_frame_of_the_others() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let repo = folder.join("python-request-inside/repo");
    let before = map_of(&repo, &readers).expect("a map");
    let gone = "celery-beat:check-payments";
    let mut now = map_of(&repo, &readers).expect("a map");
    now.map.parts.retain(|part| part.name.as_str() != gone);
    now.map.relations.retain(|own| own.from.as_str() != gone);
    let views = Views::of(&now, Some(&before), &[]);
    let mut levels = views.levels.iter();
    let level = levels.find(|level| {
        level
            .open
            .as_ref()
            .is_some_and(|own| own.as_str() == CLINIC)
    });
    let lines = level.expect("the folder").lines.iter();
    let ends: Vec<(&str, bool)> = lines
        .filter(|line| line.from.as_str() == gone)
        .map(|line| (line.to.as_str(), line.removed))
        .collect();
    assert_eq!(ends, [("python-file:clinic/bills/tasks.py", true)]);
}
