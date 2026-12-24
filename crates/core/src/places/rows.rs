//! The rows of a level (08a, "The order of the rows") and the boxes of the
//! change view only in them (08a, "The boxes of the change view only").

use std::ops::Range;

use super::ROW_LIMIT;
use super::items::Level;
use crate::levels::Band;

/// What a row holds. The rows of a level are in this order from the top,
/// and the frame holds the rows `Open`, `Code`, `Store` and `Removed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum RowKind {
    /// The path row (20b): the first row.
    Path,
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
    rows_with(level, None)
}

/// The rows of the boxes of now with rows of at most `limit` boxes, or
/// with the limit of 08a.
pub(super) fn rows_with(level: &Level, limit: Option<usize>) -> Vec<Row> {
    let now = |band: Band| -> Vec<usize> {
        (0..level.items.len())
            .filter(|&at| {
                let item = &level.items[at];
                item.now && !item.open && !item.path && item.band == band
            })
            .collect()
    };
    // The parts beside the open folder at the top have their own rows: the
    // folder is one frame (33c, D839).
    let (code, beside): (Vec<usize>, Vec<usize>) = (0..level.items.len())
        .filter(|&at| level.is_code_of_now(at))
        .partition(|&at| level.holder.is_none() || level.items[at].held);
    let top = code
        .iter()
        .map(|&at| level.items[at].rank)
        .max()
        .unwrap_or(0);
    // The ones that use the parts of the folder are above it.
    let is_above = |at: &usize| level.items[*at].rank > top;
    let (above, beside): (Vec<usize>, Vec<usize>) = beside.into_iter().partition(is_above);
    let mut ranks: Vec<Vec<usize>> = vec![Vec::new(); top + 1];
    for at in code {
        ranks[level.items[at].rank].push(at);
    }
    let bands = [Band::UsesLevel, Band::Job, Band::Store, Band::UsedByLevel];
    let [uses, jobs, stores, used_by] = bands.map(now);
    // The band `store` has two groups: the data, then the outside
    // services, each by part (21d).
    let (outside, data): (Vec<usize>, Vec<usize>) =
        stores.iter().partition(|&&at| level.items[at].outside);
    let sizes: Vec<usize> = ranks.iter().map(Vec::len).collect();
    let limit = limit.unwrap_or_else(|| {
        let groups = [
            jobs.len(),
            data.len(),
            outside.len(),
            above.len() + beside.len(),
        ];
        row_limit(&sizes, &groups, [uses.len(), used_by.len()])
    });

    let mut rows: Vec<Row> = Vec::new();
    if !level.path.is_empty() {
        rows.push(Row {
            kind: RowKind::Path,
            boxes: level.path.iter().map(|(at, _, _)| *at).collect(),
        });
    }
    rows.extend(cut(RowKind::UsesLevel, &uses, limit));
    rows.extend(level.open.map(|open| Row {
        kind: RowKind::Open,
        boxes: vec![open],
    }));
    // 2b. The jobs, above the code that they run (21d).
    rows.extend(cut(RowKind::Store, &jobs, limit));
    rows.extend(cut(RowKind::Code, &above, limit));
    rows.extend(cut(RowKind::Code, &ranks[top], limit));
    // The middle groups, made from rank 0 up, listed from the highest.
    for group in middle(&sizes[..top], limit).into_iter().rev() {
        rows.extend(cut(RowKind::Code, &ranks[group].concat(), limit));
    }
    rows.extend(cut(RowKind::Code, &beside, limit));
    rows.extend(cut(RowKind::Store, &data, limit));
    rows.extend(cut(RowKind::Store, &outside, limit));
    rows.extend(cut(RowKind::UsedByLevel, &used_by, limit));
    rows
}

/// The middle groups (08a, step 2), as ranges of the ranks from 0 up: two
/// ranks next to each other share a row when they fit in it. `sizes` has
/// the number of boxes of each rank below the highest.
fn middle(sizes: &[usize], limit: usize) -> Vec<Range<usize>> {
    let mut groups = Vec::new();
    let mut l = 0;
    while l < sizes.len() {
        let two = l + 1 < sizes.len() && sizes[l + 1] > 0 && sizes[l] + sizes[l + 1] <= limit;
        let end = if two { l + 2 } else { l + 1 };
        groups.push(l..end);
        l = end;
    }
    groups
}

/// The number of boxes of now from which a level has wide rows (D244).
pub(super) const LARGE_LEVEL: usize = 40;
/// The width of a box with its gap, and the height of a row with its gap,
/// of a level and of its outside parts: 204 + 34, 96 + 54 and 54 + 54.
const PITCH_X: usize = 238;
const PITCH_Y: usize = 150;
const OUTSIDE_PITCH_Y: usize = 108;

/// The most boxes of a row of a level (08a, step 3): 6, or in a level of
/// more than 40 boxes the number that shows the picture largest in a
/// window of 3 to 2, the smallest such number (D244). `ranks` has the
/// number of code parts of each rank; `groups` the number of boxes of the
/// jobs, the data, the outside services and the parts beside the open
/// folder; `outside` of the bands
/// `uses-level` and `used-by-level`.
fn row_limit(ranks: &[usize], groups: &[usize; 4], outside: [usize; 2]) -> usize {
    let total: usize = ranks.iter().chain(groups).chain(&outside).sum();
    if total <= LARGE_LEVEL {
        return ROW_LIMIT;
    }
    let (last, lower) = ranks.split_last().unwrap_or((&0, &[]));
    let [uses, used_by] = outside;
    let mut best = (usize::MAX, ROW_LIMIT);
    for limit in ROW_LIMIT..=total {
        // The width alone is already worse than the best picture.
        let width = 2 * PITCH_X * limit;
        if width >= best.0 {
            break;
        }
        let code: usize = middle(lower, limit)
            .into_iter()
            .map(|group| lower[group].iter().sum::<usize>().div_ceil(limit))
            .sum();
        let inside: usize = groups.iter().map(|group| group.div_ceil(limit)).sum();
        let rows = code + last.div_ceil(limit) + inside;
        let outside = uses.div_ceil(limit) + used_by.div_ceil(limit);
        let height = 3 * (PITCH_Y * rows + OUTSIDE_PITCH_Y * outside);
        best = best.min((width.max(height), limit));
    }
    best.1
}

/// A group cut into rows of at most `limit` boxes; no empty row.
fn cut(kind: RowKind, group: &[usize], limit: usize) -> Vec<Row> {
    group
        .chunks(limit)
        .map(|boxes| Row {
            kind,
            boxes: boxes.to_vec(),
        })
        .collect()
}

/// Adds the boxes of the change view only, by part (08a, steps 1 and 2).
/// Gives the numbers of the rows that hold only boxes of the change view
/// only, from the top.
pub(super) fn add_change_only(level: &Level, rows: &mut Vec<Row>, least: usize) -> Vec<usize> {
    // Rows as wide as the widest row of now, and never under the limit of
    // the rows of now (6 in 08a).
    let widest = rows
        .iter()
        .filter(|row| row.kind != RowKind::Path)
        .map(|row| row.boxes.len())
        .max()
        .unwrap_or(0);
    let limit = widest.max(least);
    let only: Vec<usize> = (0..level.items.len())
        .filter(|&at| !level.items[at].now)
        .collect();
    // 1. The removed rows, before the rows of the band `used-by-level`.
    let removed: Vec<usize> = only
        .iter()
        .copied()
        .filter(|&at| !level.items[at].band.is_outside())
        .collect();
    // The ones of the open folder stay in it.
    let (held, removed): (Vec<usize>, Vec<usize>) =
        removed.iter().partition(|&&at| level.items[at].held);
    let is_held = |row: &Row| row.boxes.iter().any(|&at| level.items[at].held);
    if let Some(last) = rows.iter().rposition(is_held) {
        rows.splice(last + 1..last + 1, cut(RowKind::Removed, &held, limit));
    }
    let at = rows
        .iter()
        .position(|row| row.kind == RowKind::UsedByLevel)
        .unwrap_or(rows.len());
    rows.splice(at..at, cut(RowKind::Removed, &removed, limit));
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
            let room = limit
                .saturating_sub(rows[last].boxes.len())
                .min(boxes.len());
            rows[last].boxes.extend(boxes.drain(..room));
        }
        let first = usize::from(rows.first().is_some_and(|row| row.kind == RowKind::Path));
        let at = match (last, kind) {
            (Some(last), _) => last + 1,
            (None, RowKind::UsesLevel) => first,
            (None, _) => rows.len(),
        };
        rows.splice(at..at, cut(kind, &boxes, limit));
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
    fn a_level_of_40_boxes_or_fewer_has_rows_of_6() {
        assert_eq!(row_limit(&[1], &[0, 0, 0, 0], [0, 0]), 6);
        assert_eq!(row_limit(&[40], &[0, 0, 0, 0], [0, 0]), 6);
        assert_eq!(row_limit(&[10, 10, 10], &[0, 2, 0, 0], [4, 4]), 6);
    }

    #[test]
    fn a_larger_level_has_the_row_width_that_fits_a_window_of_3_to_2() {
        assert_eq!(row_limit(&[41], &[0, 0, 0, 0], [0, 0]), 6);
        assert_eq!(row_limit(&[79], &[0, 0, 0, 0], [0, 0]), 9);
        assert_eq!(row_limit(&[150], &[0, 0, 0, 0], [0, 0]), 12);
        // Many thin ranks: no group has more than 40 boxes, and rows of 6
        // would make one tall column.
        let ranks = [12, 11, 9, 8, 7, 6, 6, 5, 4, 3, 3, 5];
        let limit = row_limit(&ranks, &[0, 0, 0, 0], [5, 2]);
        assert!((8..=12).contains(&limit), "{limit}");
    }
}
