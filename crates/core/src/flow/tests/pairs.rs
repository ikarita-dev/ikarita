//! The two columns of the helpers (33c, D1173).

use super::super::pairs::is_worth;
use super::{FOLDERS, changed_part, core};
use crate::build::CoreMap;
use crate::change::made_levels;
use crate::levels::Level;
use crate::places::checks::problems;
use crate::places::{BoxPlace, LevelPlaces, places};
use crate::request::Changed;
use crate::tests::name;

/// The shop with helpers of these numbers. Each one has a line to a helper,
/// to a box of each other column, to the pages and to the database, and one
/// from the way in.
fn shop(extras: std::ops::Range<usize>) -> CoreMap {
    let more: Vec<String> = extras.map(|at| format!("extra{at:02}")).collect();
    let mut modules = FOLDERS.to_vec();
    modules.extend(more.iter().map(String::as_str));
    let mut core = core(&modules);
    let mut database = core.map.parts[0].clone();
    database.name = name("database:postgresql");
    database.role = ikarita_model::Role::Data;
    core.map.parts.push(database);
    let line = core.map.relations[0].clone();
    for own in &more {
        let own = name(&format!("module:shop::{own}"));
        let to = ["clock", "orders", "stock"].map(|to| name(&format!("module:shop::{to}")));
        let ends = to.into_iter().chain([name("database:postgresql")]);
        let ends = ends.map(|to| (own.clone(), to));
        for (from, to) in ends.chain([(name("module:shop::routes"), own.clone())]) {
            let mut line = line.clone();
            (line.from, line.to) = (from, to);
            core.map.relations.push(line);
        }
    }
    core.map.sort();
    core
}

fn app(levels: &[Level]) -> &Level {
    let app = levels.iter().find(|own| own.flow.is_some());
    app.expect("the App")
}

/// The helpers in their order: row by row, and the left one first.
fn helpers(placed: &LevelPlaces) -> Vec<&BoxPlace> {
    let boxes = placed.boxes.iter();
    let mut own: Vec<_> = boxes
        .filter(|item| item.height.value() < 30.0 && item.kind.is_none())
        .collect();
    own.sort_by(|a, b| {
        (a.y.value(), a.x.value())
            .partial_cmp(&(b.y.value(), b.x.value()))
            .expect("a number")
    });
    own
}

fn columns(own: &[&BoxPlace]) -> usize {
    let mut all: Vec<String> = own.iter().map(|item| item.x.to_string()).collect();
    all.sort();
    all.dedup();
    all.len()
}

/// Two columns only for a picture that is too large for the window, and only
/// when it is then one tenth larger.
#[test]
fn the_second_column_is_for_a_picture_that_is_then_much_larger() {
    // A window has 1168 × 810 points for the picture.
    assert!(!is_worth((1168, 810), || (1000, 700)));
    assert!(is_worth((1168, 900), || (1168, 810)));
    // 810 of 1000 is 81.0 %, and one tenth more is 89.1 %.
    assert!(is_worth((900, 1000), || (900, 909)));
    assert!(!is_worth((900, 1000), || (900, 910)));
    // A picture that is too wide does not get larger when it gets less high.
    assert!(!is_worth((1500, 1000), || (1560, 700)));
}

/// Up to twelve rows the picture fits: it stays as it is.
#[test]
fn a_picture_that_fits_keeps_one_column() {
    let core = shop(0..8);
    let levels = made_levels(&core, None);
    let placed = places(&app(&levels).page_picture(&core.map, "shop"));
    assert_eq!(problems(&placed), Vec::<String>::new());
    assert_eq!(columns(&helpers(&placed)), 1);
}

/// The most used helper is at the left, the next one at its right. No line
/// goes through a box, from the left and from the right column.
#[test]
fn a_high_picture_has_its_helpers_in_two_columns() {
    let core = shop(0..20);
    let levels = made_levels(&core, None);
    let full = app(&levels).in_full.as_deref().expect("a full picture");
    let placed = places(&full.page_picture(&core.map, "shop"));
    assert_eq!(problems(&placed), Vec::<String>::new());
    let own = helpers(&placed);
    assert_eq!((own.len(), columns(&own)), (23, 2));
    assert_eq!(own[0].part.as_str(), "module:shop::clock");
    let flow = full.flow.as_ref().expect("a flow");
    let order: Vec<_> = flow.boxes.iter().map(|item| &item.part).collect();
    let at = |item: &BoxPlace| order.iter().position(|part| **part == item.part);
    let places: Vec<_> = own.iter().map(|item| at(item)).collect();
    assert!(places.is_sorted() && places[0] == Some(0));
    // Each one has its lines, also the one to the database below.
    let ends = placed.lines.iter().filter(|line| !line.path.is_empty());
    let below = ends.filter(|line| line.to.as_str() == "database:postgresql");
    assert!(below.count() >= 20);
}

/// The number of the columns of the helpers in the view Change, and of the
/// removed helpers there.
fn in_change(now: &CoreMap, before: &CoreMap, changed: std::ops::Range<usize>) -> (usize, usize) {
    let changes = changed.map(|at| changed_part(&format!("module:shop::extra{at:02}")));
    let changes: Vec<_> = changes.collect();
    let changed = Changed::of(&changes);
    let levels = made_levels(now, Some(&before.map));
    let levels = crate::flow::with_flows(levels, now, Some(&before.map), Some(&changed));
    let level = app(&levels);
    let change = level.in_change.as_deref().unwrap_or(level);
    let placed = places(&change.page_picture(&now.map, "shop"));
    assert_eq!(problems(&placed), Vec::<String>::new());
    let own = helpers(&placed);
    let removed = own.iter().filter(|item| item.removed).count();
    (columns(&own), removed)
}

/// A removed helper takes a place of the two columns too. The boxes of now
/// decide the columns: with many removed ones, each other helper keeps the
/// place that it has in the view Structure.
#[test]
fn new_and_removed_helpers_have_a_place_in_the_view_change() {
    let (now, before) = (shop(0..24), shop(24..38));
    assert_eq!(in_change(&now, &before, 0..24), (2, 14));
    assert_eq!(in_change(&shop(0..4), &shop(4..34), 0..4), (1, 30));
}

/// Two lines that come to one box at the same place have one word: two equal
/// words on each other are hard to read.
#[test]
fn two_lines_to_one_box_have_one_word_at_one_place() {
    let core = shop(0..20);
    let levels = made_levels(&core, None);
    let mut level = app(&levels).clone();
    let flow = level.flow.as_mut().expect("a flow");
    let at = level
        .lines
        .iter()
        .position(|line| line.to.as_str() == "database:postgresql");
    let (line, mut look) = at
        .map(|at| (level.lines[at].clone(), flow.lines[at].clone()))
        .expect("the line");
    look.word = Some("calls".to_owned());
    level.lines.extend([line.clone(), line]);
    flow.lines.extend([look.clone(), look]);
    let placed = places(&level.page_picture(&core.map, "shop"));
    let words = placed.lines.iter().filter_map(|line| line.word.as_ref());
    assert_eq!(words.filter(|word| word.text == "calls").count(), 1);
}
