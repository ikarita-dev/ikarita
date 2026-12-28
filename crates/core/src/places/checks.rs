//! The rules that the tests check on the places of a level (08b, "Tests",
//! checks 2 to 5, and the rule of the words of a mark of 12b). Only the
//! tests use this module.

mod groups;
mod request;
mod route;
mod words;

pub use words::problems as word_problems;

use route::{enters, points, segments};

use super::{BoxPlace, Direction, LevelPlaces, LinePlace};
use crate::request::Look;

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
    // The open folder of a picture of 08a is a frame too (33c, D839).
    let is_frame = |item: &&BoxPlace| item.look == Some(Look::Frame);
    let looks = placed.boxes.iter().filter(|item| item.look.is_some());
    if !looks.clone().all(|item| is_frame(&item)) {
        let now = placed.now.iter().flat_map(|now| request::problems(now));
        return request::problems(placed).into_iter().chain(now).collect();
    }
    let mut problems = Vec::new();
    let mut all: Vec<(String, Rect)> = placed
        .boxes
        .iter()
        .filter(|item| !is_frame(item))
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
    // The head and the path boxes are boxes for each rule (20b).
    if let Some(head) = &placed.head {
        let rect = Rect {
            x: head.x.value(),
            y: head.y.value(),
            width: head.width.value(),
            height: head.height.value(),
        };
        all.push(("(head)".to_owned(), rect));
    }
    for (at, item) in placed.path.iter().enumerate() {
        let rect = Rect {
            x: item.x.value(),
            y: item.y.value(),
            width: item.width.value(),
            height: item.height.value(),
        };
        all.push((format!("(path {at})"), rect));
    }
    let quiet = request::quiet(placed);
    let parts = all.len();
    all.extend(quiet);
    for holder in looks {
        let frame = Rect::of(holder);
        for (name, rect) in &all {
            if rect.overlaps(frame) && !request::inside(*rect, frame) {
                problems.push(format!("the box {name} is on the frame of {}", holder.part));
            }
        }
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
        for (name, rect) in &all[..parts] {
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
        for (name, rect) in request::quiet(placed) {
            if rect.right() > fx + fw || rect.bottom() > bottoms[1] {
                problems.push(format!("the box {name} is outside the frame"));
            }
        }
        // 5. With the height of now, each box of now is inside the frame.
        for item in placed.boxes.iter().filter(|item| !item.change_only) {
            let rect = Rect::of(item);
            let inside = rect.x >= fx
                && rect.right() <= fx + fw
                && rect.y >= fy
                // The open folder is higher with its removed parts: the
                // places of now have its own height.
                && rect.bottom() <= bottoms[usize::from(is_frame(&item))];
            if !item.band.is_outside() && !inside {
                problems.push(format!("the box {} is outside the frame of now", item.part));
            }
        }
    }
    for line in &placed.lines {
        problems.extend(line_problems(placed, line, &all));
    }
    if let Some(path) = &placed.contains {
        problems.extend(contains_problems(placed, path, &all));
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
            let across = |rect: Rect, y: f64| y >= rect.y && y <= rect.bottom();
            near(first.0, from.right())
                && near(arrow.0, to.x)
                && near(last.0, arrow.0 - 7.0)
                && near(first.1, arrow.1)
                && across(from, first.1)
                && across(to, arrow.1)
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
        // Only the picture of a request has it.
        Direction::Left => false,
    };
    if !ends {
        problems.push(format!(
            "{name} does not start and end on its boxes: {}",
            line.path
        ));
    }
    // 3. No part of the route is inside a box, also one of its own: a
    // route meets its two boxes only at its end points. Each part of the
    // path is tested exactly against the area of each box.
    let parts = segments(&line.path).unwrap_or_default();
    'parts: for part in parts {
        for (other, rect) in all {
            if enters(part, *rect) {
                problems.push(format!("{name} goes through the box {other}"));
                break 'parts;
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

/// The rules 3 and 5 for the line "contains" (20b): it starts at the
/// middle of the bottom of the last path box, ends at the middle of the top
/// of the head, enters no box and has a gate at the top of the frame.
fn contains_problems(placed: &LevelPlaces, path: &str, all: &[(String, Rect)]) -> Vec<String> {
    let find = |name: &str| {
        all.iter()
            .find(|(item, _)| item == name)
            .map(|(_, rect)| *rect)
    };
    let last = format!("(path {})", placed.path.len().saturating_sub(1));
    let (Some(from), Some(to)) = (find(&last), find("(head)")) else {
        return vec!["the line contains has an end with no box".to_owned()];
    };
    let Some(points) = points(path) else {
        return vec![format!("the line contains cannot be read: {path}")];
    };
    let (Some(&first), Some(&end)) = (points.first(), points.last()) else {
        return vec!["the line contains is empty".to_owned()];
    };
    let mut problems = Vec::new();
    let middle = |rect: Rect| rect.x + rect.width / 2.0;
    if !(near(first.0, middle(from))
        && near(first.1, from.bottom())
        && near(end.0, middle(to))
        && near(end.1, to.y))
    {
        problems.push(format!(
            "the line contains does not start and end on its boxes: {path}"
        ));
    }
    for part in segments(path).unwrap_or_default() {
        if let Some((name, _)) = all.iter().find(|(_, rect)| enters(part, *rect)) {
            problems.push(format!("the line contains goes through the box {name}"));
            break;
        }
    }
    if let Some(frame) = &placed.frame {
        let border = frame.y.value();
        let gate = points.windows(2).any(|pair| {
            near(pair[0].0, pair[1].0)
                && near(pair[0].1, border - 8.0)
                && near(pair[1].1, border + 8.0)
        });
        if !gate {
            problems.push(format!(
                "the line contains has no gate at the border {border}"
            ));
        }
    }
    problems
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
    // The rows with no box: the path row, and the row of the open part or
    // of the head.
    for (row, items) in rows.iter_mut().enumerate() {
        if placed.boxes.iter().all(|item| item.row != row) {
            items.push(format!("row {row} with no box"));
        }
    }
    rows.into_iter().filter(|row| !row.is_empty()).collect()
}
