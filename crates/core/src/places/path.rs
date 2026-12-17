//! The ports of the lines on the boxes and the path of each line (08b,
//! "The ports", "The path", "To the next box", "To a further box").

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::items::Level;
use super::layout::Placement;
use super::routes::{Shape, StepKind, count};
use super::rows::Row;
use super::{Arrow, Decimal, Direction, GATE};

/// The arrow head covers this length at the end of a path.
const HEAD: f64 = 7.0;
/// The ports use the middle 76 % of a side, from 0.12 to 0.88.
const PORT_START: f64 = 0.12;
const PORT_SPAN: f64 = 0.76;
/// The rise of an arc: 14 + min(22, 6 × c).
const ARC_RISE: f64 = 14.0;
const ARC_MORE: f64 = 22.0;
const ARC_STEP: f64 = 6.0;

/// The path text and the arrow of each line, in the order of the lines.
pub(super) fn paths(
    level: &Level,
    rows: &[Row],
    placement: &Placement,
    shapes: &[Shape],
) -> Vec<(String, Arrow)> {
    let ports = ports(level, placement, shapes);
    let bottom = |at: usize| placement.y[at] + level.items[at].height;
    level
        .edges
        .iter()
        .zip(shapes)
        .enumerate()
        .map(|(line, (edge, shape))| match shape {
            Shape::Next => {
                let y = placement.y[edge.from] + level.items[edge.from].height / 2.0;
                let x1 = placement.x[edge.from] + level.items[edge.from].width;
                let x2 = placement.x[edge.to];
                let mut path = Path::start(x1, y);
                path.line(x2 - HEAD, y);
                (path.text, arrow(x2, y, Direction::Right))
            }
            Shape::Arc => {
                let y = placement.y[edge.from];
                let (x1, x2) = (ports[&(line, 0)], ports[&(line, 1)]);
                let rise = ARC_RISE
                    + ARC_MORE.min(ARC_STEP * columns(rows, placement, edge.from, edge.to));
                let mut path = Path::start(x1, y);
                path.curve([x1, y - rise, x2, y - rise - HEAD, x2, y - HEAD]);
                (path.text, arrow(x2, y, Direction::Down))
            }
            Shape::Between {
                upper,
                lower,
                down,
                steps,
            } => {
                let (port_u, port_l) = (ports[&(line, 0)], ports[&(line, 1)]);
                // The x of each pass or gate on the path.
                let mut xs: Vec<f64> = steps.iter().map(|step| step.x).collect();
                let mut after = port_l;
                for (x, step) in xs.iter_mut().zip(steps).rev() {
                    if step.kind == (StepKind::Gate { top: true }) {
                        *x = after;
                    }
                    after = *x;
                }
                let mut before = port_u;
                for (x, step) in xs.iter_mut().zip(steps) {
                    if step.kind == (StepKind::Gate { top: false }) {
                        *x = before;
                    }
                    before = *x;
                }
                let mut points = vec![(port_u, bottom(*upper))];
                for (&x, step) in xs.iter().zip(steps) {
                    points.push((x, step.y - GATE));
                    points.push((x, step.y + step.height + GATE));
                }
                points.push((port_l, placement.y[*lower]));
                let arrow = if *down {
                    if let Some(last) = points.last_mut() {
                        last.1 -= HEAD;
                    }
                    arrow(port_l, placement.y[*lower], Direction::Down)
                } else {
                    points[0].1 += HEAD;
                    arrow(port_u, bottom(*upper), Direction::Up)
                };
                (Path::through(&points), arrow)
            }
        })
        .collect()
}

/// The path of the line "contains" (20b): from the middle of the bottom of
/// the last path box to the middle of the top of the head, through its
/// passes and its gate, with no arrow head.
pub(super) fn contains_path(level: &Level, placement: &Placement, shape: &Shape) -> String {
    let Shape::Between {
        upper,
        lower,
        steps,
        ..
    } = shape
    else {
        return String::new();
    };
    let centre = |at: usize| placement.x[at] + level.items[at].width / 2.0;
    let mut xs: Vec<f64> = steps.iter().map(|step| step.x).collect();
    let mut after = centre(*lower);
    for (x, step) in xs.iter_mut().zip(steps).rev() {
        if step.kind == (StepKind::Gate { top: true }) {
            *x = after;
        }
        after = *x;
    }
    let mut points = vec![(
        centre(*upper),
        placement.y[*upper] + level.items[*upper].height,
    )];
    for (&x, step) in xs.iter().zip(steps) {
        points.push((x, step.y - GATE));
        points.push((x, step.y + step.height + GATE));
    }
    points.push((centre(*lower), placement.y[*lower]));
    Path::through(&points)
}

/// |column of `to` − column of `from`|: the places of the two boxes in
/// their row, from 0.
fn columns(rows: &[Row], placement: &Placement, from: usize, to: usize) -> f64 {
    let column = |at: usize| {
        placement.row_of[at]
            .and_then(|row| rows[row].boxes.iter().position(|&other| other == at))
            .unwrap_or(0)
    };
    count(column(from).abs_diff(column(to)))
}

fn arrow(x: f64, y: f64, direction: Direction) -> Arrow {
    Arrow {
        x: Decimal::of(x),
        y: Decimal::of(y),
        direction,
    }
}

/// One port on a side: its next x and its key (line, end).
type Port = (f64, (usize, usize));

/// The x of each port, by (line, 0) for the first port of the line and
/// (line, 1) for the second (08b, "The ports").
fn ports(level: &Level, placement: &Placement, shapes: &[Shape]) -> BTreeMap<(usize, usize), f64> {
    let centre = |at: usize| placement.x[at] + level.items[at].width / 2.0;
    // By (box, bottom side): each port with its next x and its port key.
    let mut sides: BTreeMap<(usize, bool), Vec<Port>> = BTreeMap::new();
    for (line, (edge, shape)) in level.edges.iter().zip(shapes).enumerate() {
        match shape {
            Shape::Next => {}
            Shape::Arc => {
                let side = sides.entry((edge.from, false)).or_default();
                side.push((centre(edge.to), (line, 0)));
                let side = sides.entry((edge.to, false)).or_default();
                side.push((centre(edge.from), (line, 1)));
            }
            Shape::Between {
                upper,
                lower,
                steps,
                ..
            } => {
                let first = steps.first().map_or(centre(*lower), |step| step.x);
                let last = steps.last().map_or(centre(*upper), |step| step.x);
                sides
                    .entry((*upper, true))
                    .or_default()
                    .push((first, (line, 0)));
                sides
                    .entry((*lower, false))
                    .or_default()
                    .push((last, (line, 1)));
            }
        }
    }
    let mut ports = BTreeMap::new();
    for ((at, _), mut side) in sides {
        // A stable sort: on equal values, the order in which they came.
        side.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = count(side.len());
        for (k, (_, key)) in side.into_iter().enumerate() {
            let share = PORT_START + PORT_SPAN * (count(k) + 0.5) / n;
            ports.insert(key, placement.x[at] + level.items[at].width * share);
        }
    }
    ports
}

/// The text of a path (08b, "The text form", step 4).
struct Path {
    text: String,
}

impl Path {
    fn start(x: f64, y: f64) -> Self {
        Path {
            text: format!("M{} {}", Decimal::of(x), Decimal::of(y)),
        }
    }

    fn line(&mut self, x: f64, y: f64) {
        let _ = write!(self.text, "L{} {}", Decimal::of(x), Decimal::of(y));
    }

    fn curve(&mut self, numbers: [f64; 6]) {
        self.text.push('C');
        for (at, number) in numbers.into_iter().enumerate() {
            if at > 0 {
                self.text.push(' ');
            }
            let _ = write!(self.text, "{}", Decimal::of(number));
        }
    }

    /// A path through the points: a straight line when two points have
    /// almost the same x, else a curve (08b, "The path", step 3).
    fn through(points: &[(f64, f64)]) -> String {
        let Some(&(x, y)) = points.first() else {
            return String::new();
        };
        let mut path = Path::start(x, y);
        for pair in points.windows(2) {
            let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
            if (x0 - x1).abs() < 0.5 {
                path.line(x1, y1);
            } else {
                let dy = (y1 - y0) * 0.5;
                path.curve([x0, y0 + dy, x1, y1 - dy, x1, y1]);
            }
        }
        path.text
    }
}
