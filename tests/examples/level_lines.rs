//! The levels of a snapshot (14a, "The levels"): their short form holds
//! each box and each line of the places, for each example, with its
//! `-before` example as the compared map when there is one. And for each
//! level of `example-shop` and `example-fleet`, the lines of the level and
//! of the places are the same ones in the same order.

use std::path::{Path, PathBuf};

use ikarita::history::Compared;
use ikarita::snapshot::{CodeLinks, Header, Mode, Views, snapshot_json};
use ikarita_core::{CoreMap, Level, LevelPlaces, PartTree};
use ikarita_model::{Map, Reader};
use serde_json::{Value, json};

use super::harness::map_of;
use super::long_form;

fn map(name: &str) -> CoreMap {
    let repo: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/examples")
        .join(name)
        .join("repo");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    map_of(&repo, &readers).unwrap_or_else(|error| panic!("{name} is mapped: {error}"))
}

#[test]
fn the_lines_of_the_data_and_of_the_places_of_each_level_have_one_order() {
    for name in ["example-shop", "example-fleet"] {
        let now = map(name);
        let before = map(&format!("{name}-before"));
        for compared in [None, Some(&before)] {
            let views = Views::of(&now, compared, &[]);
            let places = views.places(&now, name, &PartTree::default());
            assert_eq!(views.levels.len(), places.len(), "{name}");
            let mut removed = 0;
            for (level, placed) in views.levels.iter().zip(&places) {
                let open = &level.open;
                assert_eq!(placed.open, level.open, "{name}");
                assert_eq!(level.lines.len(), placed.lines.len(), "{name} {open:?}");
                for (line, place) in level.lines.iter().zip(&placed.lines) {
                    assert_eq!(
                        (&line.from, &line.to, line.removed),
                        (&place.from, &place.to, place.removed),
                        "{name} {open:?}"
                    );
                    removed += usize::from(line.removed);
                }
            }
            // With the compared map, removed lines are in the lists too.
            assert_eq!(compared.is_some(), removed > 0, "{name}");
        }
    }
}

/// The complete picture of `placed`, with only the boxes and the lines of
/// now when `now` is true.
fn picture(level: &Level, placed: &LevelPlaces, map: &Map, now: bool) -> Value {
    let own = placed.now.as_deref().filter(|_| now).unwrap_or(placed);
    let number = |own: ikarita_core::Decimal| -> Value {
        serde_json::from_str(&own.to_string()).expect("a number")
    };
    let boxes = own.boxes.iter().filter(|item| !now || !item.change_only);
    let boxes = boxes.map(|item| {
        let mut made = json!({
            "part": item.part, "band": item.band.as_str(),
            "x": number(item.x), "y": number(item.y),
            "width": number(item.width), "height": number(item.height),
        });
        if item.removed {
            made["removed"] = json!(true);
        }
        let look = item.look.map(ikarita_core::Look::as_str);
        for (key, value) in [
            ("look", look),
            ("name", item.name.as_deref()),
            ("text", item.text.as_deref()),
            ("kind", item.kind.as_deref()),
            ("aside", item.aside.as_deref()),
        ] {
            if let Some(value) = value {
                made[key] = json!(value);
            }
        }
        made
    });
    let lines = own.lines.iter().filter(|line| !now || !line.removed);
    let lines = lines.map(|line| {
        let is_own =
            |own: &&ikarita_core::LevelLine| (&own.from, &own.to) == (&line.from, &line.to);
        let facts = level
            .lines
            .iter()
            .find(is_own)
            .expect("the line of the level");
        let direct = facts.direct.as_ref().filter(|_| !line.removed);
        let direct = direct.map(|key| {
            let same = |own: &ikarita_model::Relation| (&own.from, &own.to) == (&key.from, &key.to);
            map.relations.iter().position(same).expect("a relation")
        });
        let mut made = json!({
            "from": line.from, "to": line.to, "direct": direct,
            "insideCount": facts.inside_count, "exact": facts.exact,
            "quiet": line.quiet, "removed": line.removed,
            "path": long_form::points(&line.path),
        });
        if !line.path.is_empty() {
            made["arrow"] = json!({
                "x": number(line.arrow.x), "y": number(line.arrow.y),
                "direction": line.arrow.direction.as_str(),
            });
        }
        let word = line.word.as_ref();
        made["word"] = word.map_or(
            Value::Null,
            |word| json!({ "text": word.text, "x": number(word.x), "y": number(word.y) }),
        );
        made
    });
    json!({ "boxes": boxes.collect::<Vec<_>>(), "lines": lines.collect::<Vec<_>>(), "parts": level.parts })
}

fn same(read: &Value, wanted: &Value, case: &str) {
    for key in ["boxes", "lines", "parts"] {
        let (read, wanted) = (&read[key], &wanted[key]);
        let lists = [read, wanted].map(|own| own.as_array().expect("a list"));
        assert_eq!(lists[0].len(), lists[1].len(), "{case}: {key}");
        for (read, wanted) in lists[0].iter().zip(lists[1]) {
            assert_eq!(read, wanted, "{case}: {key}");
        }
    }
}

/// Reads the snapshot back and compares each picture; gives the number of
/// the pictures of the view Change and of the ones with each helper.
fn check(name: &str, now: &CoreMap, before: Option<&CoreMap>) -> (usize, usize) {
    let views = Views::of(now, before, &[]);
    let tree = PartTree::default();
    let compared = Compared {
        case: "no-commit",
        commit: None,
        time: None,
        since: None,
        message: None,
    };
    let header = Header {
        made: 0,
        mode: Mode::File,
        repository: name,
        commit: None,
        uncommitted: false,
        start: String::new(),
        compared,
        ages: &[],
        code_links: CodeLinks::default(),
        description_files: None,
        served: false,
    };
    let text = snapshot_json(&header, now, &views, &tree, &[]);
    let read = long_form::levels(&serde_json::from_str(&text).expect("the snapshot"));
    assert_eq!(read.len(), views.levels.len(), "{name}");
    let placed = |level: &Level| level.page_places(&now.map, &now.tree, name, &tree);
    let mut found = (0, 0);
    for (level, read) in views.levels.iter().zip(&read) {
        let case = format!("{name} {:?}", level.open);
        assert_eq!(read["open"], json!(level.open), "{case}");
        let pictures = [
            Some(level),
            level.in_full.as_deref(),
            level.in_change.as_deref(),
        ];
        for own in pictures.into_iter().flatten() {
            ends_have_names(own, now, before, &case);
        }
        let own = placed(level);
        same(read, &picture(level, &own, &now.map, true), &case);
        // The view Change has its own picture, or the first one.
        let change = read.get("change").unwrap_or(read);
        let wanted = match level.in_change.as_deref() {
            Some(level) => picture(level, &placed(level), &now.map, false),
            None => picture(level, &own, &now.map, false),
        };
        same(change, &wanted, &format!("{case}, change"));
        found.0 += usize::from(read.get("change").is_some());
        assert_eq!(
            read.get("full").is_some(),
            level.in_full.is_some(),
            "{case}"
        );
        if let Some(level) = level.in_full.as_deref() {
            let (own, read) = (placed(level), &read["full"]);
            same(read, &picture(level, &own, &now.map, true), &case);
            let change = Some(&read["change"]).filter(|own| !own.is_null());
            let wanted = picture(level, &own, &now.map, false);
            same(change.unwrap_or(read), &wanted, &format!("{case}, full"));
            found.1 += 1;
        }
    }
    found
}

/// Each end of each line is a box of its picture, a part or the open folder:
/// the card and the ways of Impact say the name of each one.
fn ends_have_names(level: &Level, now: &CoreMap, before: Option<&CoreMap>, case: &str) {
    let maps = || [Some(now), before].into_iter().flatten();
    for line in &level.lines {
        for end in [&line.from, &line.to] {
            let is_part = |own: &CoreMap| own.map.parts.iter().any(|part| part.name == *end);
            // The group of the services of the first picture (33j) is a frame,
            // and the jobs of one kind beside an open folder too (33i).
            let is_group = ["services outside", "Celery schedules outside"].contains(&end.as_str());
            let is_box = is_group || level.boxes.iter().any(|own| own.part == *end);
            assert!(
                is_box || level.open.as_ref() == Some(end) || maps().any(is_part),
                "{case}: {end:?} has no box and no name"
            );
        }
    }
}

#[test]
fn the_short_form_of_the_levels_holds_each_picture_of_each_example() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let all = std::fs::read_dir(&folder).expect("the examples");
    let mut names: Vec<String> = all
        .map(|own| {
            own.expect("an example")
                .file_name()
                .into_string()
                .expect("a name")
        })
        .filter(|name| folder.join(name).join("repo").is_dir())
        .collect();
    names.sort();
    let mut found = (0, 0);
    for name in names.iter().filter(|name| !name.ends_with("-before")) {
        let now = map(name);
        let before = format!("{name}-before");
        let before = names.contains(&before).then(|| map(&before));
        let own = check(name, &now, before.as_ref());
        found = (found.0 + own.0, found.1 + own.1);
    }
    // No example hides helpers behind `+N more`: the tests of the page do.
    assert!(found.0 > 0, "{found:?}");
}
