//! The places of now (08a, "The places of now"; D271): the places that
//! the structure view and the impact view draw. The rows of the change
//! view only (a removed row, a row of outside boxes whose lines are all
//! removed) take room in the places of the change view. Without them, a
//! removed row left an empty band between the frame and the outside row
//! under it in the two other views.
//!
//! The places of now keep the rows, the order in each row and the width
//! W of the change view, so each box of now keeps its x (D38); only the
//! y of the rows, the frame and the routes of the lines of now to a box
//! that moves change.

use std::collections::{HashMap, HashSet};

use super::items::{Edge, Level};
use super::rows::Row;
use super::{LevelPlaces, LinePlace, frame, layout, output, routes};

/// The places of now of a level with its final rows and width, or `None`
/// when they are the places of the change view for each box and line of
/// now.
pub(super) fn places_of_now(
    level: &Level,
    rows: &[Row],
    width: f64,
    all: &LevelPlaces,
) -> Option<LevelPlaces> {
    if level.items.iter().all(|item| item.now) {
        return None;
    }
    let (now, number) = now_level(level);
    let rows: Vec<Row> = rows
        .iter()
        .filter_map(|row| {
            let boxes: Vec<usize> = row.boxes.iter().filter_map(|&at| number[at]).collect();
            (!boxes.is_empty()).then_some(Row {
                kind: row.kind,
                boxes,
            })
        })
        .collect();
    let mut placement = layout::place_in(&now, &rows, false, width);
    let frame = frame::frame(&now, &rows, &mut placement);
    let (shapes, contains) = routes::routes(&now, &rows, &placement, frame.as_ref());
    let mut placed = output::output(
        &now,
        &rows,
        &placement,
        frame.as_ref(),
        &shapes,
        contains.as_ref(),
    );
    placed.lines = lines_of_now(all, &placed);
    (!same_for_now(all, &placed)).then_some(placed)
}

/// The level of the boxes of now and the lines of now only, and the
/// number of each box of `level` in it. Each line of now joins two boxes
/// of now (08a, "A box of now").
fn now_level(level: &Level) -> (Level, Vec<Option<usize>>) {
    let mut number = vec![None; level.items.len()];
    let mut items = Vec::new();
    for (at, item) in level.items.iter().enumerate() {
        if item.now {
            number[at] = Some(items.len());
            items.push(item.clone());
        }
    }
    let edges = level
        .edges
        .iter()
        .filter(|edge| !edge.removed)
        .filter_map(|edge| {
            Some(Edge {
                from: number[edge.from]?,
                to: number[edge.to]?,
                removed: false,
            })
        })
        .collect();
    let now = Level {
        items,
        edges,
        open: level.open.and_then(|at| number[at]),
        path: level
            .path
            .iter()
            .filter_map(|(at, name, text)| Some((number[*at]?, name.clone(), text.clone())))
            .collect(),
        head: level.head.clone(),
        least: level.least,
        holder: level.holder.clone(),
    };
    (now, number)
}

/// The lines in the order of the lines of the change view, so the page
/// pairs each with the line of the data at the same place (14a). A line
/// of now with an end that moves takes its route of the places of now;
/// each other line keeps its route of the change view, which stays
/// between the same boxes (a removed line: these views never draw it). So
/// the snapshot holds only the routes that change (12g, D261).
fn lines_of_now(all: &LevelPlaces, now: &LevelPlaces) -> Vec<LinePlace> {
    let before: HashMap<&str, _> = all
        .boxes
        .iter()
        .map(|item| (item.part.as_str(), item.y))
        .collect();
    let moved: HashSet<&str> = now
        .boxes
        .iter()
        .filter(|item| before.get(item.part.as_str()) != Some(&item.y))
        .map(|item| item.part.as_str())
        .collect();
    let by_pair: HashMap<(&str, &str), &LinePlace> = now
        .lines
        .iter()
        .map(|line| ((line.from.as_str(), line.to.as_str()), line))
        .collect();
    all.lines
        .iter()
        .map(|line| {
            let (from, to) = (line.from.as_str(), line.to.as_str());
            let moves = moved.contains(from) || moved.contains(to);
            match by_pair.get(&(from, to)) {
                Some(&found) if !line.removed && moves => found.clone(),
                _ => line.clone(),
            }
        })
        .collect()
}

/// True when each box of now, each line of now, the frame of now, the
/// head and the line "contains" have the same places in both.
fn same_for_now(all: &LevelPlaces, now: &LevelPlaces) -> bool {
    let boxes = all
        .boxes
        .iter()
        .filter(|item| !item.change_only)
        .map(|item| (&item.part, item.x, item.y, item.height));
    let lines_now = |placed: &LevelPlaces| -> Vec<(String, String)> {
        placed
            .lines
            .iter()
            .filter(|line| !line.removed)
            .map(|line| (line.path.clone(), line.arrow.y.to_string()))
            .collect()
    };
    let frame_of_now = all
        .frame
        .map(|frame| (frame.x, frame.y, frame.width, frame.height_now));
    let frame = now
        .frame
        .map(|frame| (frame.x, frame.y, frame.width, frame.height));
    let of_now = now.boxes.iter();
    boxes.eq(of_now.map(|item| (&item.part, item.x, item.y, item.height)))
        && lines_now(all) == lines_now(now)
        && frame_of_now == frame
        && all.head == now.head
        && all.contains == now.contains
}
