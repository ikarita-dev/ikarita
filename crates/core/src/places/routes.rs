//! The parts of the route of each line (08b): a line in one row, and for
//! a line between rows its passes, its gates and the spread of the lines
//! side by side in one space.

use std::collections::BTreeMap;

use super::GAP_X;
use super::frame::Frame;
use super::holder::{around, holder};
use super::items::Level;
use super::layout::{Placement, held_rows, row_height};
use super::rows::{Row, RowKind};

/// A pass is free when its ideal x is more than this outside the boxes of
/// its row, or past the box of the open part.
const PASS_MARGIN: f64 = 12.0;
/// The most spread of the lines in one space, and the largest step.
const SPREAD: f64 = 24.0;
const SPREAD_STEP: f64 = 3.2;

/// The form of the route of one line.
#[derive(Clone, Debug)]
pub(super) enum Shape {
    /// To the next box at the right in the same row.
    Next,
    /// To a further box in the same row: a low arc above the row.
    Arc,
    /// Between rows: the upper box U, the lower box L, `down` when `from`
    /// is U, and the passes and gates in order of their y.
    Between {
        upper: usize,
        lower: usize,
        down: bool,
        steps: Vec<Step>,
    },
}

/// One pass or gate of a line between rows.
#[derive(Clone, Debug)]
pub(super) struct Step {
    /// The y and the height of the row of a pass; the y of the border and
    /// 0 for a gate.
    pub y: f64,
    pub height: f64,
    pub kind: StepKind,
    /// The x of a pass, after the spread; the first x of a gate (08b,
    /// "The gates", step 3), before the spread.
    pub x: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum StepKind {
    /// A pass: its row, its ideal x and its space, when it took one.
    Pass {
        row: usize,
        ideal: f64,
        space: Option<usize>,
    },
    /// A gate at the top (true) or at a bottom (false) of the frame.
    Gate { top: bool },
}

/// The route of each line, in the order of the lines, and the route of
/// the line "contains" from the last path box down to the head (20b): it
/// follows the rules of a line between rows, and its passes spread with
/// the passes of the lines.
pub(super) fn routes(
    level: &Level,
    rows: &[Row],
    placement: &Placement,
    frame: Option<&Frame>,
) -> (Vec<Shape>, Option<Shape>) {
    let row_of = |at: usize| placement.row_of[at].unwrap_or(0);
    let column = |at: usize| {
        rows[row_of(at)]
            .boxes
            .iter()
            .position(|&other| other == at)
            .unwrap_or(0)
    };
    let mut shapes: Vec<Shape> = level
        .edges
        .iter()
        .map(|edge| {
            let (from_row, to_row) = (row_of(edge.from), row_of(edge.to));
            if from_row == to_row {
                return if column(edge.to) == column(edge.from) + 1 {
                    Shape::Next
                } else {
                    Shape::Arc
                };
            }
            let down = from_row < to_row;
            let (upper, lower) = if down {
                (edge.from, edge.to)
            } else {
                (edge.to, edge.from)
            };
            let steps = steps(level, rows, placement, frame, upper, lower);
            Shape::Between {
                upper,
                lower,
                down,
                steps,
            }
        })
        .collect();
    let contains = match (level.path.last(), level.open) {
        (Some(&(upper, _, _)), Some(lower)) => Some(Shape::Between {
            upper,
            lower,
            down: true,
            steps: steps(level, rows, placement, frame, upper, lower),
        }),
        _ => None,
    };
    let has_contains = contains.is_some();
    shapes.extend(contains);
    spread(&mut shapes);
    let contains = if has_contains { shapes.pop() } else { None };
    (shapes, contains)
}

/// The passes and the gates of a line from U down to L, in order of y,
/// with the first x of each gate.
fn steps(
    level: &Level,
    rows: &[Row],
    placement: &Placement,
    frame: Option<&Frame>,
    upper: usize,
    lower: usize,
) -> Vec<Step> {
    let centre = |at: usize| placement.x[at] + level.items[at].width / 2.0;
    let bottom_u = placement.y[upper] + level.items[upper].height;
    let y_l = placement.y[lower];
    let (centre_u, centre_l) = (centre(upper), centre(lower));
    let (row_u, row_l) = (
        placement.row_of[upper].unwrap_or(0),
        placement.row_of[lower].unwrap_or(0),
    );
    // The frame of an open folder that the line crosses with no end in it.
    let held = held_rows(level, rows);
    let ends_in_folder = held.contains(&row_u) || held.contains(&row_l);
    let folder = holder(level, rows, placement).filter(|_| !ends_in_folder);
    let mut steps = Vec::new();
    for (number, row) in rows.iter().enumerate().take(row_l).skip(row_u + 1) {
        let row_y = placement.row_y[number];
        let height = row_height(level, row);
        let t = (row_y + height / 2.0 - bottom_u) / (y_l - bottom_u);
        let ideal = centre_u + (centre_l - centre_u) * t;
        if let Some(folder) = folder.as_ref().filter(|_| held.contains(&number)) {
            // One pass beside the frame for all its rows, from its top to
            // its bottom: no line goes under the name of the folder.
            if held.first() == Some(&number) {
                let (x, space) = around(folder, ideal);
                steps.push(Step {
                    y: folder.y.value(),
                    height: folder.height.value(),
                    kind: StepKind::Pass {
                        row: number,
                        ideal,
                        space,
                    },
                    x,
                });
            }
            continue;
        }
        let (x, space) = pass(level, row, placement, ideal);
        let x = match (space, frame) {
            (None, Some(frame)) if row.kind.is_inside() => {
                let (low, high) = frame.limits();
                high.min(low.max(x))
            }
            _ => x,
        };
        steps.push(Step {
            y: row_y,
            height,
            kind: StepKind::Pass {
                row: number,
                ideal,
                space,
            },
            x,
        });
    }
    for (border, top) in frame.map(Frame::borders).unwrap_or_default() {
        if bottom_u <= border && y_l >= border {
            steps.push(Step {
                y: border,
                height: 0.0,
                kind: StepKind::Gate { top },
                x: 0.0,
            });
        }
    }
    steps.sort_by(|a, b| a.y.total_cmp(&b.y));
    first_x_of_gates(&mut steps, centre_u, centre_l);
    steps
}

/// The x of a pass in one row, and the space that it took (08b, "The
/// passes", steps 2 to 4).
fn pass(level: &Level, row: &Row, placement: &Placement, ideal: f64) -> (f64, Option<usize>) {
    let half_gap = GAP_X / 2.0;
    let right = |at: usize| placement.x[at] + level.items[at].width;
    let (Some(&first), Some(&last)) = (row.boxes.first(), row.boxes.last()) else {
        return (ideal, None);
    };
    if row.kind == RowKind::Open {
        return if ideal <= right(first) + PASS_MARGIN {
            (right(first) + half_gap, Some(1))
        } else {
            (ideal, None)
        };
    }
    if ideal < placement.x[first] - PASS_MARGIN || ideal > right(last) + PASS_MARGIN {
        return (ideal, None);
    }
    let mut spaces: Vec<f64> = row
        .boxes
        .iter()
        .map(|&at| placement.x[at] - half_gap)
        .collect();
    spaces.push(right(last) + half_gap);
    let mut best = 0;
    for (number, &x) in spaces.iter().enumerate() {
        if (x - ideal).abs() < (spaces[best] - ideal).abs() {
            best = number;
        }
    }
    (spaces[best], Some(best))
}

/// The first x of each gate (08b, "The gates", step 3): at the top, the x
/// of the pass or gate after it, else the centre of L; at a bottom, the x
/// of the pass or gate before it, else the centre of U. The same order as
/// the path: the gates at the top from the last, then the gates at a
/// bottom from the first. The row of the open part is always between a
/// gate at the top and a gate at a bottom, so a gate never takes the x of
/// a gate that is not done yet.
pub(super) fn first_x_of_gates(steps: &mut [Step], centre_u: f64, centre_l: f64) {
    let mut after = centre_l;
    for step in steps.iter_mut().rev() {
        if step.kind == (StepKind::Gate { top: true }) {
            step.x = after;
        }
        after = step.x;
    }
    let mut before = centre_u;
    for step in steps.iter_mut() {
        if step.kind == (StepKind::Gate { top: false }) {
            step.x = before;
        }
        before = step.x;
    }
}

/// One pass in a group of one space: its ideal x, its line, its step.
type Spread = (f64, usize, usize);

/// The lines side by side in one space (08b): each group of passes of one
/// row and one space, by ideal x, then by the order of the lines, moves
/// apart by a step of min(3.2, 24 / n).
fn spread(shapes: &mut [Shape]) {
    let mut groups: BTreeMap<(usize, usize), Vec<Spread>> = BTreeMap::new();
    for (line, shape) in shapes.iter().enumerate() {
        let Shape::Between { steps, .. } = shape else {
            continue;
        };
        for (number, step) in steps.iter().enumerate() {
            if let StepKind::Pass {
                row,
                ideal,
                space: Some(space),
            } = step.kind
            {
                groups
                    .entry((row, space))
                    .or_default()
                    .push((ideal, line, number));
            }
        }
    }
    for group in groups.values_mut() {
        group.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let size = count(group.len());
        let step = SPREAD_STEP.min(SPREAD / size);
        for (k, &(_, line, number)) in group.iter().enumerate() {
            if let Shape::Between { steps, .. } = &mut shapes[line] {
                steps[number].x += (count(k) - (size - 1.0) / 2.0) * step;
            }
        }
    }
}

/// A count as a floating-point number: exact below 2^53.
#[allow(clippy::cast_precision_loss)]
pub(super) fn count(n: usize) -> f64 {
    n as f64
}

#[cfg(test)]
mod tests {
    use super::{Step, StepKind, first_x_of_gates};

    fn step(kind: StepKind, x: f64) -> Step {
        Step {
            y: 0.0,
            height: 0.0,
            kind,
            x,
        }
    }

    #[test]
    fn a_gate_takes_the_x_of_the_pass_or_gate_next_to_it() {
        let pass = StepKind::Pass {
            row: 1,
            ideal: 0.0,
            space: None,
        };
        let (top, bottom) = (StepKind::Gate { top: true }, StepKind::Gate { top: false });
        let mut steps = [
            step(top, 0.0),
            step(pass, 100.0),
            step(pass, 140.0),
            step(bottom, 0.0),
            step(bottom, 0.0),
        ];
        first_x_of_gates(&mut steps, 10.0, 20.0);
        let xs: Vec<f64> = steps.iter().map(|step| step.x).collect();
        assert_eq!(xs, [100.0, 100.0, 140.0, 140.0, 140.0]);
        let mut alone = [step(top, 0.0)];
        first_x_of_gates(&mut alone, 10.0, 20.0);
        assert_eq!(alone[0].x, 20.0);
        let mut alone = [step(bottom, 0.0)];
        first_x_of_gates(&mut alone, 10.0, 20.0);
        assert_eq!(alone[0].x, 10.0);
    }
}
