//! The path of a line, read back from its text, and the exact test of
//! each of its parts against the area of a box (08b, "Tests", check 3):
//! a straight part is clipped to the box, and a curve is split until each
//! piece is clearly outside, clearly inside, or a straight piece shorter
//! than `FINE`. No part is tested at samples, so no box between two
//! samples is missed.

use super::Rect;

/// The size of a piece of a curve that is tested as a straight piece.
const FINE: f64 = 0.01;

/// A point of the picture.
type Point = (f64, f64);

/// One part of a path after its start.
#[derive(Clone, Copy, Debug)]
pub(super) enum Segment {
    Line(Point, Point),
    Curve([Point; 4]),
}

/// The commands of a path: the letter and its numbers.
pub(super) fn commands(path: &str) -> Option<Vec<(char, Vec<f64>)>> {
    let mut commands: Vec<(char, Vec<f64>)> = Vec::new();
    let mut rest = path;
    while let Some(letter) = rest.chars().next() {
        let end = rest[1..]
            .find(['M', 'L', 'C'])
            .map_or(rest.len(), |at| at + 1);
        let numbers: Option<Vec<f64>> = rest[1..end].split(' ').map(|n| n.parse().ok()).collect();
        commands.push((letter, numbers?));
        rest = &rest[end..];
    }
    Some(commands)
}

/// The end point of each command of a path.
pub(super) fn points(path: &str) -> Option<Vec<Point>> {
    Some(
        commands(path)?
            .into_iter()
            .filter_map(|(_, numbers)| {
                let n = numbers.len();
                (n >= 2).then(|| (numbers[n - 2], numbers[n - 1]))
            })
            .collect(),
    )
}

/// The straight parts and the curves of a path, in order; `None` when a
/// command cannot be read.
pub(super) fn segments(path: &str) -> Option<Vec<Segment>> {
    let mut segments = Vec::new();
    let mut at: Point = (0.0, 0.0);
    for (letter, n) in commands(path)? {
        match (letter, n.as_slice()) {
            ('M', [x, y]) => at = (*x, *y),
            ('L', [x, y]) => {
                segments.push(Segment::Line(at, (*x, *y)));
                at = (*x, *y);
            }
            ('C', [x1, y1, x2, y2, x, y]) => {
                segments.push(Segment::Curve([at, (*x1, *y1), (*x2, *y2), (*x, *y)]));
                at = (*x, *y);
            }
            _ => return None,
        }
    }
    Some(segments)
}

/// The area of the box more than half a point from each side, as
/// (left, right, top, bottom); `None` for a box too small to have one.
fn area(rect: Rect) -> Option<(f64, f64, f64, f64)> {
    let area = (
        rect.x + 0.5,
        rect.right() - 0.5,
        rect.y + 0.5,
        rect.bottom() - 0.5,
    );
    (area.0 < area.1 && area.2 < area.3).then_some(area)
}

/// True when the part of the path meets the area of the box (more than
/// half a point from each side).
pub(super) fn enters(segment: Segment, rect: Rect) -> bool {
    let Some(area) = area(rect) else {
        return false;
    };
    match segment {
        Segment::Line(start, end) => line_enters(start, end, area),
        Segment::Curve(points) => curve_enters(points, area, 0),
    }
}

/// The straight part clipped to the open area: true when some of it is
/// left (Liang and Barsky).
fn line_enters(start: Point, end: Point, (left, right, top, bottom): (f64, f64, f64, f64)) -> bool {
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let (mut low, mut high) = (0.0_f64, 1.0_f64);
    // Inside each side: p × t < q.
    for (p, q) in [
        (-dx, start.0 - left),
        (dx, right - start.0),
        (-dy, start.1 - top),
        (dy, bottom - start.1),
    ] {
        if p == 0.0 {
            if q <= 0.0 {
                return false;
            }
        } else if p < 0.0 {
            low = low.max(q / p);
        } else {
            high = high.min(q / p);
        }
    }
    low < high
}

/// A curve against the open area. The curve stays inside the rectangle
/// of its four points, so a piece whose rectangle misses the area misses
/// it; else the piece is split in two halves (de Casteljau).
fn curve_enters(points: [Point; 4], area: (f64, f64, f64, f64), depth: u32) -> bool {
    let (left, right, top, bottom) = area;
    let inside = |(x, y): Point| x > left && x < right && y > top && y < bottom;
    if inside(points[0]) || inside(points[3]) {
        return true;
    }
    let xs = points.map(|point| point.0);
    let ys = points.map(|point| point.1);
    let (x0, x1) = (
        xs.iter().copied().fold(f64::MAX, f64::min),
        xs.iter().copied().fold(f64::MIN, f64::max),
    );
    let (y0, y1) = (
        ys.iter().copied().fold(f64::MAX, f64::min),
        ys.iter().copied().fold(f64::MIN, f64::max),
    );
    if x1 <= left || x0 >= right || y1 <= top || y0 >= bottom {
        return false;
    }
    if (x1 - x0).max(y1 - y0) < FINE || depth >= 48 {
        return line_enters(points[0], points[3], area);
    }
    let middle = |a: Point, b: Point| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let [p0, p1, p2, p3] = points;
    let (a, b, c) = (middle(p0, p1), middle(p1, p2), middle(p2, p3));
    let (d, e) = (middle(a, b), middle(b, c));
    let split = middle(d, e);
    curve_enters([p0, a, d, split], area, depth + 1)
        || curve_enters([split, e, c, p3], area, depth + 1)
}
