//! Placing the rows (08a, "Placing the rows", "The extra space next to the
//! frame") and the order in a row (08a, "The order in a row").

use super::items::Level;
use super::rows::{Row, RowKind};
use super::{
    FRAME_BOTTOM, FRAME_INSET, FRAME_PAD, GAP_X, GAP_Y, GATE, HEAD_GAP, HOLDER_ROOM, HOLDER_SIDE,
    MARGIN, SWEEPS, growth, open_row_need,
};
use crate::levels::Band;

/// The places of the boxes of a list of rows.
#[derive(Clone, Debug)]
pub(super) struct Placement {
    /// The x and the y of each box, by its number; 0 for a box in no row.
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    /// The row of each box, by its number; `None` for a box in no row.
    pub row_of: Vec<Option<usize>>,
    /// The y of each row.
    pub row_y: Vec<f64>,
    /// The width W and the height of the picture.
    pub width: f64,
    pub height: f64,
}

/// Places the rows with the lines of now, or with all lines.
pub(super) fn place(level: &Level, rows: &[Row], all_lines: bool) -> Placement {
    // 1. and 2. The need of each row, and the width W.
    let mut highest: f64 = 0.0;
    for row in rows {
        highest = highest.max(need(level, row));
    }
    let highest = highest + 2.0 * holder_more(level, rows);
    place_in(level, rows, all_lines, highest + 2.0 * MARGIN)
}

/// Places the rows in a picture of the width W.
pub(super) fn place_in(level: &Level, rows: &[Row], all_lines: bool, width: f64) -> Placement {
    let count = level.items.len();
    let mut placement = Placement {
        x: vec![0.0; count],
        y: vec![0.0; count],
        row_of: vec![None; count],
        row_y: Vec::with_capacity(rows.len()),
        width,
        height: 0.0,
    };
    // 3. The rows from the top.
    let extra = extra_space(level, rows, all_lines);
    let mut y = MARGIN;
    for (number, row) in rows.iter().enumerate() {
        y += extra[number];
        let is_below = row.kind == RowKind::UsedByLevel;
        if let (true, Some(bottom)) = (is_below, least_bottom(level, rows, &placement)) {
            y = y.max(bottom + GAP_Y + extra[number] - FRAME_BOTTOM);
        }
        placement.row_y.push(y);
        for &at in &row.boxes {
            placement.y[at] = y;
            placement.row_of[at] = Some(number);
        }
        place_row(level, row, placement.width, &mut placement.x);
        y = y + row_height(level, row) + gap_below(level, rows, number);
    }
    // 4. The height of the picture.
    placement.height = y - rows
        .len()
        .checked_sub(1)
        .map_or(GAP_Y, |last| gap_below(level, rows, last))
        + MARGIN;
    if let Some(bottom) = least_bottom(level, rows, &placement) {
        placement.height = placement.height.max(bottom + MARGIN);
    }
    placement
}

/// The least y of the bottom of the frame, when it has a least height.
fn least_bottom(level: &Level, rows: &[Row], placement: &Placement) -> Option<f64> {
    let open = rows.iter().position(|row| row.kind == RowKind::Open)?;
    let top = placement.row_y.get(open)? - FRAME_INSET;
    (level.least > 0.0).then_some(top + level.least)
}

/// The space below a row: 54, or less between the head and a row of code
/// or store under it (20b, D265). A removed row or an outside row under the
/// head keeps 54: the bottom of now of the frame passes there.
fn gap_below(level: &Level, rows: &[Row], number: usize) -> f64 {
    let next = rows.get(number + 1).map(|row| row.kind);
    if rows[number].kind == RowKind::Open
        && level.head.is_some()
        && matches!(next, Some(RowKind::Code | RowKind::Store))
    {
        HEAD_GAP
    } else {
        GAP_Y
    }
}

/// The height of a row: all boxes of one row have the same size.
pub(super) fn row_height(level: &Level, row: &Row) -> f64 {
    row.boxes.first().map_or(0.0, |&at| level.items[at].height)
}

/// The number of centred boxes of a row: its boxes of now, which come
/// first, or all its boxes when it has no box of now.
fn centred(level: &Level, row: &Row) -> usize {
    match row.boxes.iter().filter(|&&at| level.items[at].now).count() {
        0 => row.boxes.len(),
        now => now,
    }
}

/// The width of a list of boxes: the sum of their widths plus 34 ×
/// (number of boxes − 1).
fn width_of(level: &Level, boxes: &[usize]) -> f64 {
    let mut width = 0.0;
    for &at in boxes {
        width += level.items[at].width;
    }
    let mut gaps = 0.0;
    for _ in 1..boxes.len() {
        gaps += GAP_X;
    }
    width + gaps
}

/// The need of a row (08a, step 1).
fn need(level: &Level, row: &Row) -> f64 {
    if row.kind == RowKind::Open {
        return row
            .boxes
            .first()
            .map_or(0.0, |&at| open_row_need(level.items[at].width));
    }
    let centred = centred(level, row);
    let mut tail = 0.0;
    for &at in &row.boxes[centred..] {
        tail += GAP_X + level.items[at].width;
    }
    let need = width_of(level, &row.boxes[..centred]) + 2.0 * tail;
    if level.open.is_some() && row.kind.is_code_or_store() {
        need + 2.0 * FRAME_PAD
    } else {
        need
    }
}

/// The x of each box of a row: its centred boxes centred on W / 2, and its
/// tail at the right.
fn place_row(level: &Level, row: &Row, width: f64, x: &mut [f64]) {
    let centred = centred(level, row);
    let mut next = (width - width_of(level, &row.boxes[..centred])) / 2.0;
    for &at in &row.boxes {
        x[at] = next;
        next = next + level.items[at].width + GAP_X;
    }
}

/// The extra space above each row (08a, "The extra space next to the
/// frame"). Only when a part is open.
fn extra_space(level: &Level, rows: &[Row], all_lines: bool) -> Vec<f64> {
    let mut extra = vec![0.0; rows.len()];
    if level.open.is_none() {
        return extra;
    }
    if let Some(first) = held_rows(level, rows).first() {
        extra[*first] = HOLDER_ROOM;
    }
    let lines = level.edges.iter().filter(|edge| all_lines || !edge.removed);
    // The line "contains" crosses the top of the frame too (20b).
    let (mut u, mut d) = (usize::from(!level.path.is_empty()), 0);
    for edge in lines {
        u += usize::from(level.items[edge.from].band == Band::UsesLevel);
        d += usize::from(level.items[edge.to].band == Band::UsedByLevel);
    }
    let open_row = rows.iter().position(|row| row.kind == RowKind::Open);
    if let Some(open_row) = open_row {
        if open_row > 0 {
            extra[open_row] = FRAME_INSET + 2.0 * GATE + growth(u);
        }
        if u > 0 && open_row + 1 < rows.len() {
            extra[open_row + 1] += growth(u);
        }
    }
    let first_used_by = rows.iter().position(|row| row.kind == RowKind::UsedByLevel);
    if let Some(first) = first_used_by.filter(|&first| first > 0) {
        extra[first] = FRAME_BOTTOM + 2.0 * GATE + growth(d);
    }
    extra
}

/// The rows of the open folder at the top (33c, D839).
pub(super) fn held_rows(level: &Level, rows: &[Row]) -> Vec<usize> {
    let is_held = |row: &Row| row.boxes.iter().any(|&at| level.items[at].held);
    (0..rows.len()).filter(|&at| is_held(&rows[at])).collect()
}

/// What the open folder needs more at its left (33c, D839): a line into its
/// first box from above does not meet its name.
pub(super) fn holder_more(level: &Level, rows: &[Row]) -> f64 {
    let held = held_rows(level, rows);
    let (Some((_, name)), Some(first)) = (&level.holder, held.first()) else {
        return 0.0;
    };
    let width = |row: usize| {
        let row = &rows[row];
        width_of(level, &row.boxes[..centred(level, row)])
    };
    let widest = held.iter().map(|&row| width(row)).fold(0.0, f64::max);
    let name = super::text_width(name, 2.0, 9.0, 40);
    (name - (widest - width(*first)) / 2.0 - HOLDER_SIDE).max(0.0)
}

/// The sweeps of 08a on the rows `which`: the order in each of these rows,
/// with the other end of each line of now, or of each line, as the
/// neighbours. Only the x of the swept row changes when it is placed
/// again: its need and the y of the rows do not depend on its order.
pub(super) fn sweep(
    level: &Level,
    rows: &mut [Row],
    which: &[usize],
    all_lines: bool,
    placement: &mut Placement,
) {
    let mut neighbours: Vec<Vec<usize>> = vec![Vec::new(); level.items.len()];
    for edge in level.edges.iter().filter(|edge| all_lines || !edge.removed) {
        neighbours[edge.from].push(edge.to);
        neighbours[edge.to].push(edge.from);
    }
    for pass in 0..SWEEPS {
        let order: Vec<usize> = if pass % 2 == 0 {
            which.to_vec()
        } else {
            which.iter().rev().copied().collect()
        };
        for number in order {
            let mut keyed: Vec<(usize, f64)> = rows[number]
                .boxes
                .iter()
                .map(|&at| (at, key(level, placement, &neighbours[at], at, number)))
                .collect();
            keyed.sort_by(|(a, key_a), (b, key_b)| {
                let (rank_a, rank_b) = (level.items[*a].rank, level.items[*b].rank);
                rank_b
                    .cmp(&rank_a)
                    .then(key_a.total_cmp(key_b))
                    .then(a.cmp(b))
            });
            rows[number].boxes = keyed.into_iter().map(|(at, _)| at).collect();
            place_row(level, &rows[number], placement.width, &mut placement.x);
        }
    }
}

/// The key of a box: the average of the x of the centre of its neighbours
/// in a different row, or the x of its own centre.
fn key(level: &Level, placement: &Placement, neighbours: &[usize], at: usize, row: usize) -> f64 {
    let centre = |at: usize| placement.x[at] + level.items[at].width / 2.0;
    let mut sum = 0.0;
    let mut count = 0.0;
    for &other in neighbours {
        if placement.row_of[other].is_some_and(|other_row| other_row != row) {
            sum += centre(other);
            count += 1.0;
        }
    }
    if count == 0.0 {
        centre(at)
    } else {
        sum / count
    }
}
