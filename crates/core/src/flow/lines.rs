//! The shared lines of a flow (33c, D833): one line from the way in to each
//! box that answers, and one between the boxes that answer and the ones that
//! are asked for data.

use super::layout::{Layout, Placed};
use super::places::SharedPlace;
use super::roads::{into, out};
use super::{Column, FlowPicture};
use crate::levels::LevelPicture;
use crate::places::{Arrow, Direction, WordPlace};
use crate::request::{decimal, drawn};

fn word(text: &str, x: i32, y: i32) -> WordPlace {
    WordPlace {
        text: text.to_owned(),
        x: decimal(x),
        y: decimal(y),
    }
}

/// One line with several starts and several ends, through one lane.
fn shared(
    from: &[(i32, i32)],
    to: &[(i32, i32)],
    lane: i32,
    word: WordPlace,
) -> Option<SharedPlace> {
    let top = from.iter().chain(to).map(|point| point.1).min()?;
    let low = from.iter().chain(to).map(|point| point.1).max()?;
    let mut path = String::new();
    for (x, y) in from {
        path.push_str(&format!("M{x} {y}H{lane}"));
    }
    // Down the lane, with a round corner when it ends at an arrow.
    let last = to.last().filter(|last| last.1 == low && low > top);
    if let Some((x, y)) = last {
        path.push_str(&drawn(&[(lane, top), (lane, *y), (*x, *y)]).0);
    } else {
        path.push_str(&format!("M{lane} {top}V{low}"));
    }
    let mut arrows = Vec::new();
    for (x, y) in to {
        if last != Some(&(*x, *y)) {
            path.push_str(&format!("M{lane} {y}H{}", x - 7));
        }
        arrows.push(Arrow {
            x: decimal(*x),
            y: decimal(*y),
            direction: Direction::Right,
        });
    }
    Some(SharedPlace { path, arrows, word })
}

pub(super) fn shared_lines(
    picture: &LevelPicture,
    flow: &FlowPicture,
    layout: &Layout,
) -> Vec<SharedPlace> {
    let of = |column: Column| {
        layout
            .boxes
            .iter()
            .filter(move |own| own.item.column == column && !own.item.removed)
    };
    let starts = |own: &Placed| (own.rect.x, into(own));
    let mut lines = Vec::new();
    let answers: Vec<&Placed> = of(Column::Answers).collect();
    let asked: Vec<&Placed> = of(Column::Asked).collect();
    let passes = |own: &Placed, all: &[&Placed]| {
        let mut lines = picture.lines.iter().zip(&flow.lines);
        lines.any(|(line, _)| {
            line.from == own.item.part
                && !line.removed
                && all.iter().any(|to| to.item.part == line.to)
        })
    };
    let runs: Vec<_> = of(Column::WayIn)
        .filter(|own| passes(own, &answers))
        .map(|own| (own.rect.right(), into(own)))
        .collect();
    if let Some(from) = runs.first() {
        let to: Vec<_> = answers.iter().map(|own| starts(own)).collect();
        lines.extend(shared(
            &runs,
            &to,
            layout.columns[0].lane,
            word("runs", from.0 + 4, from.1 - 9),
        ));
    }
    let asks = |own: &&Placed| passes(own, &asked);
    let from: Vec<&Placed> = if answers.is_empty() {
        of(Column::WayIn).collect()
    } else {
        answers
    }
    .into_iter()
    .filter(asks)
    .collect();
    if let (Some(first), Some(to)) = (from.first(), asked.first()) {
        let points: Vec<_> = from
            .iter()
            .map(|own| (own.rect.right(), out(own)))
            .collect();
        let ends: Vec<_> = asked.iter().map(|own| starts(own)).collect();
        // Above the first line that leaves a box, or the first arrow.
        let y = into(to).min(out(first)) - 9;
        lines.extend(shared(
            &points,
            &ends,
            layout.columns[first.column].lane,
            word("asks", first.rect.right() + 8, y),
        ));
    } else if let (Some(way_in), Some(first)) = (of(Column::WayIn).find(asks), asked.first()) {
        // Only the way in asks: its line goes under the boxes that answer.
        let before = layout.columns[first.column - 1];
        let low = layout.source.bottom() - 6;
        let start = (way_in.rect.right(), out(way_in));
        let lane = layout.columns[way_in.column].lane;
        let lead = [start, (lane, start.1), (lane, low), (before.lane + 7, low)];
        let ends: Vec<_> = asked.iter().map(|own| starts(own)).collect();
        let line = shared(
            &[(before.lane, low)],
            &ends,
            before.lane,
            word("asks", before.right + 8, into(first) - 9),
        );
        lines.extend(line.map(|line| SharedPlace {
            path: format!("{}{}", drawn(&lead).0, line.path),
            ..line
        }));
    }
    lines
}
