//! The rules that the tests check on the places of a level (08b, "Tests",
//! checks 2 to 5, and the rule of the words of a mark of 12b). Only the
//! tests use this module.

mod words;

pub use words::problems as word_problems;

use super::{BoxPlace, Direction, LevelPlaces, LinePlace};

/// A rectangle of the picture.
#[derive(Clone, Copy, Debug)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Rect {
    fn of(item: &BoxPlace) -> Self {
        Rect {
            x: item.x.value(),
            y: item.y.value(),
            width: item.width.value(),
            height: item.height.value(),
        }
    }

    fn right(self) -> f64 {
        self.x + self.width
    }

    fn bottom(self) -> f64 {
        self.y + self.height
    }

    /// True when the two rectangles share an area.
    fn overlaps(self, other: Rect) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }

    /// True when the point is inside, more than half a point from each
    /// side.
    fn holds(self, (x, y): (f64, f64)) -> bool {
        x > self.x + 0.5 && x < self.right() - 0.5 && y > self.y + 0.5 && y < self.bottom() - 0.5
    }
}

/// The values are rounded to one decimal, so two values that the spec
/// makes equal can differ by this much.
const CLOSE: f64 = 0.11;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= CLOSE
}

/// Each break of the rules 2, 3 and 5 of 08b and of the rule of the words
/// of a mark (12b, "Where a line meets a box"), as a text. Empty when the
/// places keep them.
#[must_use]
pub fn problems(placed: &LevelPlaces) -> Vec<String> {
    let mut problems = Vec::new();
    let mut all: Vec<(String, Rect)> = placed
        .boxes
        .iter()
        .map(|item| (item.part.to_string(), Rect::of(item)))
        .collect();
    if let Some(open) = &placed.open_part {
        let rect = Rect {
            x: open.x.value(),
            y: open.y.value(),
            width: open.width.value(),
            height: open.height.value(),
        };
        all.push((format!("{} (open)", open.part), rect));
    }
    // 2. No box overlaps another box, the box of the open part or the
    // frame border.
    for (at, (name, rect)) in all.iter().enumerate() {
        for (other, other_rect) in &all[at + 1..] {
            if rect.overlaps(*other_rect) {
                problems.push(format!("the box {name} overlaps the box {other}"));
            }
        }
    }
    if let Some(frame) = &placed.frame {
        let (fx, fy, fw) = (frame.x.value(), frame.y.value(), frame.width.value());
        let bottoms = [frame.height_now.value(), frame.height.value()].map(|h| fy + h);
        for (name, rect) in &all {
            let crosses_x = |e: f64| rect.x < e && e < rect.right();
            let crosses_y = |e: f64| rect.y < e && e < rect.bottom();
            let side =
                (crosses_x(fx) || crosses_x(fx + fw)) && rect.y < bottoms[1] && rect.bottom() > fy;
            let border = [fy, bottoms[0], bottoms[1]].into_iter().any(crosses_y)
                && rect.x < fx + fw
                && rect.right() > fx;
            if side || border {
                problems.push(format!("the box {name} crosses the frame border"));
            }
        }
        // 5. With the height of now, each box of now is inside the frame.
        for item in placed.boxes.iter().filter(|item| !item.change_only) {
            let rect = Rect::of(item);
            let inside = rect.x >= fx
                && rect.right() <= fx + fw
                && rect.y >= fy
                && rect.bottom() <= bottoms[0];
            if !item.band.is_outside() && !inside {
                problems.push(format!("the box {} is outside the frame of now", item.part));
            }
        }
    }
    for line in &placed.lines {
        problems.extend(line_problems(placed, line, &all));
    }
    problems.extend(words::problems(placed));
    problems
}

/// The rules 3 and 5 for one line.
fn line_problems(placed: &LevelPlaces, line: &LinePlace, all: &[(String, Rect)]) -> Vec<String> {
    let name = format!("the line {} -> {}", line.from, line.to);
    let find = |part: &str| {
        all.iter()
            .find(|(name, _)| name == part)
            .map(|(_, rect)| *rect)
    };
    let (Some(from), Some(to)) = (find(line.from.as_str()), find(line.to.as_str())) else {
        return vec![format!("{name} has an end with no box")];
    };
    let Some(points) = points(&line.path) else {
        return vec![format!(
            "{name} has a path that cannot be read: {}",
            line.path
        )];
    };
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
        return vec![format!("{name} has an empty path")];
    };
    let arrow = (line.arrow.x.value(), line.arrow.y.value());
    let on_top =
        |rect: Rect, (x, y): (f64, f64)| near(y, rect.y) && x >= rect.x && x <= rect.right();
    let on_bottom =
        |rect: Rect, (x, y): (f64, f64)| near(y, rect.bottom()) && x >= rect.x && x <= rect.right();
    let mut problems = Vec::new();
    // 3. The line starts and ends on the sides of its two boxes.
    let ends = match line.arrow.direction {
        Direction::Right => {
            near(first.0, from.right())
                && near(arrow.0, to.x)
                && near(last.0, arrow.0 - 7.0)
                && near(first.1, arrow.1)
        }
        Direction::Down => {
            on_top(to, arrow)
                && near(last.0, arrow.0)
                && near(last.1, arrow.1 - 7.0)
                && (on_bottom(from, first) || on_top(from, first))
        }
        Direction::Up => {
            on_bottom(to, arrow)
                && near(first.0, arrow.0)
                && near(first.1, arrow.1 + 7.0)
                && on_top(from, last)
        }
    };
    if !ends {
        problems.push(format!(
            "{name} does not start and end on its boxes: {}",
            line.path
        ));
    }
    // 3. No part of the route is inside a box that is not one of its ends.
    let others: Vec<&(String, Rect)> = all
        .iter()
        .filter(|(part, _)| part != line.from.as_str() && part != line.to.as_str())
        .collect();
    'segments: for (hull, points) in samples(&line.path) {
        // A segment stays inside the rectangle of its points and control
        // points, so only the boxes that meet it are tried.
        let near: Vec<&&(String, Rect)> = others
            .iter()
            .filter(|(_, rect)| rect.overlaps(hull))
            .collect();
        for &point in &points {
            if let Some((other, _)) = near.iter().find(|(_, rect)| rect.holds(point)) {
                problems.push(format!("{name} goes through the box {other}"));
                break 'segments;
            }
        }
    }
    // 5. A line that crosses a border of the frame has a gate there.
    if let Some(frame) = &placed.frame {
        let fy = frame.y.value();
        let (upper, lower) = if from.y < to.y {
            (from, to)
        } else {
            (to, from)
        };
        for border in [fy, fy + frame.height_now.value(), fy + frame.height.value()] {
            let crosses = upper.y != lower.y && upper.bottom() <= border && lower.y >= border;
            let gate = points.windows(2).any(|pair| {
                near(pair[0].0, pair[1].0)
                    && near(pair[0].1, border - 8.0)
                    && near(pair[1].1, border + 8.0)
            });
            if crosses && !gate {
                problems.push(format!("{name} has no gate at the border {border}"));
            }
        }
    }
    problems
}

/// The end point of each command of a path.
fn points(path: &str) -> Option<Vec<(f64, f64)>> {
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

/// The commands of a path: the letter and its numbers.
fn commands(path: &str) -> Option<Vec<(char, Vec<f64>)>> {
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

/// Points along each segment of the path (24 on each), with the
/// rectangle of the points and control points of the segment.
fn samples(path: &str) -> Vec<(Rect, Vec<(f64, f64)>)> {
    let mut samples = Vec::new();
    let mut at: (f64, f64) = (0.0, 0.0);
    for (letter, n) in commands(path).unwrap_or_default() {
        let (mut x0, mut y0, mut x1, mut y1) = (at.0, at.1, at.0, at.1);
        for pair in n.chunks(2) {
            if let [x, y] = pair {
                (x0, y0, x1, y1) = (x0.min(*x), y0.min(*y), x1.max(*x), y1.max(*y));
            }
        }
        let hull = Rect {
            x: x0 - 1.0,
            y: y0 - 1.0,
            width: x1 - x0 + 2.0,
            height: y1 - y0 + 2.0,
        };
        let mut points = Vec::new();
        for step in 0..=24 {
            let t = f64::from(step) / 24.0;
            let point = match (letter, n.as_slice()) {
                ('L', [x, y]) => (at.0 + (x - at.0) * t, at.1 + (y - at.1) * t),
                ('C', [x1, y1, x2, y2, x, y]) => {
                    let u = 1.0 - t;
                    let b = |p0: f64, p1: f64, p2: f64, p3: f64| {
                        u * u * u * p0
                            + 3.0 * u * u * t * p1
                            + 3.0 * u * t * t * p2
                            + t * t * t * p3
                    };
                    (b(at.0, *x1, *x2, *x), b(at.1, *y1, *y2, *y))
                }
                (_, [x, y]) => (*x, *y),
                _ => at,
            };
            points.push(point);
        }
        samples.push((hull, points));
        if n.len() >= 2 {
            at = (n[n.len() - 2], n[n.len() - 1]);
        }
    }
    samples
}

/// The rows of now (08b, check 4): for each row that holds a box of now,
/// from the top, its parts of now from left to right. The box of the open
/// part is a row of its own.
#[must_use]
pub fn rows_of_now(placed: &LevelPlaces) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = vec![Vec::new(); placed.row_count];
    for item in placed.boxes.iter().filter(|item| !item.change_only) {
        rows[item.row].push(item.part.to_string());
    }
    let open_row =
        (0..placed.row_count).find(|&row| placed.boxes.iter().all(|item| item.row != row));
    if let (Some(open), Some(row)) = (&placed.open_part, open_row) {
        rows[row].push(format!("{} (open)", open.part));
    }
    rows.into_iter().filter(|row| !row.is_empty()).collect()
}
