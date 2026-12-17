//! The rows of a level (08a, "The order of the rows") and the boxes of the
//! change view only in them (08a, "The boxes of the change view only").

use super::ROW_LIMIT;
use super::items::Level;
use crate::levels::Band;

/// What a row holds. The rows of a level are in this order from the top,
/// and the frame holds the rows `Open`, `Code`, `Store` and `Removed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum RowKind {
    UsesLevel,
    Open,
    Code,
    Store,
    Removed,
    UsedByLevel,
}

impl RowKind {
    /// A row inside the frame of an open part: it has the limits of 08a.
    pub(super) fn is_inside(self) -> bool {
        matches!(
            self,
            RowKind::Open | RowKind::Code | RowKind::Store | RowKind::Removed
        )
    }

    /// A row of the band `code` or `store`, also a removed row.
    pub(super) fn is_code_or_store(self) -> bool {
        matches!(self, RowKind::Code | RowKind::Store | RowKind::Removed)
    }
}

/// One row: the numbers of its boxes, left to right.
#[derive(Clone, Debug)]
pub(super) struct Row {
    pub kind: RowKind,
    pub boxes: Vec<usize>,
}

/// The rows of the boxes of now, in the order of 08a, before the order in
/// a row.
pub(super) fn rows_of_now(level: &Level) -> Vec<Row> {
    let now = |band: Band| -> Vec<usize> {
        (0..level.items.len())
            .filter(|&at| {
                let item = &level.items[at];
                item.now && !item.open && item.band == band
            })
            .collect()
    };
    let mut groups: Vec<(RowKind, Vec<usize>)> = vec![(RowKind::UsesLevel, now(Band::UsesLevel))];
    if let Some(open) = level.open {
        groups.push((RowKind::Open, vec![open]));
    }
    let code: Vec<usize> = (0..level.items.len())
        .filter(|&at| level.is_code_of_now(at))
        .collect();
    let top = code
        .iter()
        .map(|&at| level.items[at].rank)
        .max()
        .unwrap_or(0);
    let rank = |r: usize| -> Vec<usize> {
        code.iter()
            .copied()
            .filter(|&at| level.items[at].rank == r)
            .collect()
    };
    groups.push((RowKind::Code, rank(top)));
    // The middle groups, made from rank 0 up, then listed from the highest.
    let mut middle: Vec<Vec<usize>> = Vec::new();
    let mut l = 0;
    while l < top {
        let a = rank(l);
        let b = if l + 1 < top { rank(l + 1) } else { Vec::new() };
        if !b.is_empty() && a.len() + b.len() <= ROW_LIMIT {
            middle.push(a.into_iter().chain(b).collect());
            l += 2;
        } else {
            middle.push(a);
            l += 1;
        }
    }
    groups.extend(middle.into_iter().rev().map(|group| (RowKind::Code, group)));
    groups.push((RowKind::Store, now(Band::Store)));
    groups.push((RowKind::UsedByLevel, now(Band::UsedByLevel)));
    let mut rows = Vec::new();
    for (kind, group) in groups {
        rows.extend(cut(kind, &group));
    }
    rows
}

/// The most boxes of a row of a group (08a, step 3): 6; for a group of
/// more than 40 boxes, the square root of its number, rounded up, so that
/// a folder of 150 files fills the window and is not one tall column
/// (D239). Each group of today's maps has 40 boxes or fewer.
fn row_limit(group: usize) -> usize {
    if group <= LARGE_GROUP {
        return ROW_LIMIT;
    }
    let mut side = ROW_LIMIT;
    while side * side < group {
        side += 1;
    }
    side
}

/// The size of a group from which its rows are wider than 6 boxes.
const LARGE_GROUP: usize = 40;

/// A group cut into rows of at most `row_limit` boxes; no empty row.
fn cut(kind: RowKind, group: &[usize]) -> Vec<Row> {
    group
        .chunks(row_limit(group.len()))
        .map(|boxes| Row {
            kind,
            boxes: boxes.to_vec(),
        })
        .collect()
}

/// Adds the boxes of the change view only, by part (08a, steps 1 and 2).
/// Gives the numbers of the rows that hold only boxes of the change view
/// only, from the top.
pub(super) fn add_change_only(level: &Level, rows: &mut Vec<Row>) -> Vec<usize> {
    let only: Vec<usize> = (0..level.items.len())
        .filter(|&at| !level.items[at].now)
        .collect();
    // 1. The removed rows, before the rows of the band `used-by-level`.
    let removed: Vec<usize> = only
        .iter()
        .copied()
        .filter(|&at| !level.items[at].band.is_outside())
        .collect();
    let at = rows
        .iter()
        .position(|row| row.kind == RowKind::UsedByLevel)
        .unwrap_or(rows.len());
    rows.splice(at..at, cut(RowKind::Removed, &removed));
    // 2. The outside boxes, after the boxes of now of their band.
    for (band, kind) in [
        (Band::UsesLevel, RowKind::UsesLevel),
        (Band::UsedByLevel, RowKind::UsedByLevel),
    ] {
        let mut boxes: Vec<usize> = only
            .iter()
            .copied()
            .filter(|&at| level.items[at].band == band)
            .collect();
        if boxes.is_empty() {
            continue;
        }
        let last = rows.iter().rposition(|row| row.kind == kind);
        if let Some(last) = last {
            let room = ROW_LIMIT
                .saturating_sub(rows[last].boxes.len())
                .min(boxes.len());
            rows[last].boxes.extend(boxes.drain(..room));
        }
        let at = match (last, kind) {
            (Some(last), _) => last + 1,
            (None, RowKind::UsesLevel) => 0,
            (None, _) => rows.len(),
        };
        rows.splice(at..at, cut(kind, &boxes));
    }
    // The rows of the change view only: each row of now keeps at least
    // one box of now (the row of the open part has its box).
    (0..rows.len())
        .filter(|&row| rows[row].boxes.iter().all(|&at| !level.items[at].now))
        .collect()
}

#[cfg(test)]
mod limit_tests {
    use super::row_limit;

    #[test]
    fn a_group_of_more_than_40_boxes_has_wider_rows() {
        assert_eq!(row_limit(1), 6);
        assert_eq!(row_limit(40), 6);
        assert_eq!(row_limit(41), 7);
        assert_eq!(row_limit(79), 9);
        assert_eq!(row_limit(150), 13);
    }
}
