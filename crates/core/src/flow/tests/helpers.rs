//! The list of the helpers with `+N more` (33c), and the view Change of it.

use std::collections::BTreeSet;

use super::{FOLDERS, changed_part, core, drawn};
use crate::change::{PartChange, made_levels};
use crate::places::checks::problems;
use crate::places::places;
use crate::request::Changed;
use crate::tests::name;

/// A long list of helpers ends with a row, and the picture keeps its rules.
#[test]
fn a_long_list_of_helpers_has_a_last_row() {
    let more: Vec<String> = (0..12).map(|at| format!("extra{at:02}")).collect();
    let mut modules = FOLDERS.to_vec();
    modules.extend(more.iter().map(String::as_str));
    let placed = drawn(&core(&modules), None);
    assert_eq!(problems(&placed), Vec::<String>::new());
    let shown = |name: &str| placed.boxes.iter().any(|item| item.part.as_str() == name);
    // The one that other parts use stays; the last ones by name go.
    assert!(shown("module:shop::clock"));
    assert!(!shown("module:shop::report"));
    let rows: Vec<&str> = placed.rows.iter().map(|row| row.text.as_str()).collect();
    assert_eq!(rows, ["orders/", "layout.html", "+4 more"]);
    // The picture with each helper, for the click on this row.
    let levels = made_levels(&core(&modules), None);
    let full = levels.iter().find_map(|own| own.in_full.as_deref());
    let full = places(
        &full
            .expect("a full picture")
            .page_picture(&core(&modules).map, "shop"),
    );
    assert_eq!(problems(&full), Vec::<String>::new());
    let has = |name: &str| full.boxes.iter().any(|item| item.part.as_str() == name);
    assert!(has("module:shop::report") && has("module:shop::extra11"));
    assert!(full.rows.iter().all(|row| !row.more));
}

/// The view Change shows each changed helper, also when all the places have
/// a changed one.
#[test]
fn a_changed_helper_is_never_hidden() {
    let more: Vec<String> = (0..20).map(|at| format!("extra{at:02}")).collect();
    let mut modules = FOLDERS.to_vec();
    modules.extend(more.iter().map(String::as_str));
    let core = core(&modules);
    for count in [1, 15] {
        let changes: Vec<PartChange> = (20 - count..20)
            .map(|at| changed_part(&format!("module:shop::extra{at:02}")))
            .collect();
        let changed = Changed::of(&changes);
        let flow = &core.flows[0];
        let (hidden, row) =
            crate::flow::more::hidden(flow, &flow.boxes, Some(&changed), &BTreeSet::new());
        assert!(changes.iter().all(|own| !hidden.contains(&own.part)));
        assert_eq!(row.count, hidden.len());
        assert_eq!(hidden.len(), 23 - count.max(11));
    }
}

/// The picture of the view Change has both ends of a new line, also when no
/// file of the helper changed. Each line with no box at an end has no route.
#[test]
fn a_new_line_to_a_helper_shows() {
    let more: Vec<String> = (0..20).map(|at| format!("extra{at:02}")).collect();
    let mut modules = FOLDERS.to_vec();
    modules.extend(more.iter().map(String::as_str));
    let before = core(&modules);
    let mut now = core(&modules);
    let (from, to) = (name("module:shop::orders"), name("module:shop::extra19"));
    let mut line = now.map.relations[0].clone();
    (line.from, line.to) = (from.clone(), to.clone());
    now.map.relations.push(line);
    now.map
        .relations
        .sort_by(|a, b| (&a.from, &a.to).cmp(&(&b.from, &b.to)));
    let changed = Changed::of(&[]);
    let levels = made_levels(&now, Some(&before.map));
    let levels = crate::flow::with_flows(levels, &now, Some(&before.map), Some(&changed));
    let app = levels
        .iter()
        .find(|own| own.flow.is_some())
        .expect("the App");
    let drawn = |level: &crate::levels::Level| {
        let placed = places(&level.page_picture(&now.map, "shop"));
        assert_eq!(problems(&placed), Vec::<String>::new());
        let mut lines = placed.lines.iter();
        let line = lines.find(|line| line.from == from && line.to == to);
        let has_box = placed.boxes.iter().any(|item| item.part == to);
        (has_box, !line.expect("the line").path.is_empty())
    };
    assert_eq!(drawn(app), (false, false));
    let change = app.in_change.as_deref().expect("the view Change");
    assert_eq!(drawn(change), (true, true));
}
