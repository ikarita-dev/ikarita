//! The route of each line of the picture of a request (33b, "The lines"):
//! on the grid, from the side of one box to the side of another, never
//! through a box, a head or a row. Whole numbers only, and one order of the
//! steps with the same cost: the same picture gives the same routes.

mod far;
mod find;
mod search;

use self::search::Search;
use super::shapes::{GRID, Rect};

/// The cost of one step, of a corner, of a step on a different line, of a
/// crossing, and of a step over the border of a frame.
const STEP: u32 = 2;
const CORNER: u32 = 16;
const ON_LINE: u32 = 160;
const BESIDE_SAME: u32 = 1;
const CROSSING: u32 = 14;
const BORDER: u32 = 30;
/// A step on a border, not over it.
const ON_BORDER: u32 = 200;
/// A step in the lane beside a border: a line there looks like the border.
const NEAR: u32 = 2;
/// A step between the small boxes at the side.
const AVOIDED: u32 = 400;
/// A step in a frame that holds no end of the line.
const FOREIGN: u32 = 40;
/// A port away from the middle of its side costs a little.
const OFF_MIDDLE: u32 = 1;

/// The steps of a search for the best route of a quiet line.
const ENOUGH: usize = 400;

/// The four directions: right, down, left, up.
const STEPS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// One end of a line: a box, and whether each of its sides can have a port.
#[derive(Clone, Copy, Debug)]
pub(super) struct End {
    pub rect: Rect,
    /// The number of the box, so that two lines to one box can join.
    pub number: usize,
    /// True for a frame: a line can start inside it on the way out.
    pub frame: bool,
}

/// The lines on one step: a new line can join them when all go to its box.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Used {
    No,
    /// All of them go to the box with this number.
    To(usize),
    /// They go to more than one box, or something else drew one.
    Mixed,
}

impl Used {
    fn and(self, to: usize) -> Self {
        match self {
            Used::No => Used::To(to),
            Used::To(before) if before == to => self,
            _ => Used::Mixed,
        }
    }
}

/// The grid of one picture, with the routes so far.
pub(super) struct Router {
    columns: i32,
    rows: i32,
    blocked: Vec<bool>,
    border: Vec<bool>,
    near: Vec<bool>,
    /// Where a line passes only when there is no other way.
    avoided: Vec<bool>,
    /// The lines on each step to the right and down.
    used: [Vec<Used>; 2],
    /// True to look near the second box first: the same cost in less time, and
    /// at times another one of two routes with the same cost.
    pub direct: bool,
    /// True for the lines that only a selected end shows: after some steps,
    /// a good route is enough, and not the best one.
    pub quiet: bool,
    /// True for a picture with each file of a full folder: it has some hundred
    /// quiet lines, and one of them can pass over another.
    pub is_long: bool,
    /// True when a line passes beside a frame that holds none of its ends.
    pub closed: bool,
    frames: Vec<Rect>,
    /// The frames around each point, one bit for each of the first 32.
    holders: Vec<u32>,
    search: Search,
}

impl Router {
    /// A grid for a picture of this size.
    pub(super) fn new(width: i32, height: i32) -> Self {
        let (columns, rows) = (width / GRID + 1, height / GRID + 1);
        let count = usize::try_from(columns * rows).unwrap_or(0);
        Router {
            columns,
            rows,
            blocked: vec![false; count],
            border: vec![false; count],
            near: vec![false; count],
            avoided: vec![false; count],
            used: [vec![Used::No; count], vec![Used::No; count]],
            direct: false,
            quiet: false,
            is_long: false,
            closed: false,
            frames: Vec::new(),
            holders: vec![0; count],
            search: Search::new(count * 4),
        }
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.columns && y < self.rows)
            .then(|| usize::try_from(y * self.columns + x).ok())
            .flatten()
    }

    fn cells(&self, rect: &Rect) -> Vec<(usize, i32, i32)> {
        let from = |value: i32| value.div_euclid(GRID) + i32::from(value.rem_euclid(GRID) != 0);
        let mut cells = Vec::new();
        for y in from(rect.y)..=rect.bottom().div_euclid(GRID) {
            for x in from(rect.x)..=rect.right().div_euclid(GRID) {
                cells.extend(self.at(x, y).map(|at| (at, x, y)));
            }
        }
        cells
    }

    /// The steps of a route that something else drew.
    pub(super) fn take(&mut self, route: &[(i32, i32)]) {
        for pair in route.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let axis = usize::from(a.0 == b.0);
            let (mut x, mut y) = (a.0.min(b.0) / GRID, a.1.min(b.1) / GRID);
            for _ in 0..((a.0 - b.0).abs() + (a.1 - b.1).abs()) / GRID {
                if let Some(at) = self.at(x, y) {
                    self.used[axis][at] = Used::Mixed;
                }
                (x, y) = if axis == 0 { (x + 1, y) } else { (x, y + 1) };
            }
        }
    }

    /// No line passes here.
    pub(super) fn block(&mut self, rect: &Rect) {
        for (at, _, _) in self.cells(rect) {
            self.blocked[at] = true;
        }
    }

    /// A line passes here only when there is no other way.
    pub(super) fn avoid(&mut self, rect: &Rect) {
        for (at, _, _) in self.cells(rect) {
            self.avoided[at] = true;
        }
    }

    /// A line passes this border only when it must.
    pub(super) fn frame(&mut self, rect: &Rect) {
        if let Some(bit) = u32::try_from(self.frames.len())
            .ok()
            .and_then(|at| 1u32.checked_shl(at))
        {
            for (at, _, _) in self.cells(rect) {
                self.holders[at] |= bit;
            }
        }
        self.frames.push(*rect);
        let wide = Rect {
            x: rect.x - GRID,
            y: rect.y - GRID,
            width: rect.width + 2 * GRID,
            height: rect.height + 2 * GRID,
        };
        for (at, x, y) in self.cells(&wide) {
            let (x, y) = (x * GRID, y * GRID);
            let beside = |value: i32, side: i32| (value - side).abs() <= GRID;
            if [rect.x, rect.right()].iter().any(|side| beside(x, *side))
                || [rect.y, rect.bottom()].iter().any(|side| beside(y, *side))
            {
                self.near[at] = true;
            }
            if !rect.has(x, y) {
                continue;
            }
            if x == rect.x || x == rect.right() || y == rect.y || y == rect.bottom() {
                self.border[at] = true;
            }
        }
    }

    /// The ports of a box: the point on its border, the direction out of
    /// the box, and the distance from the middle of the side.
    fn ports(&self, end: &End) -> Vec<(usize, usize, u32)> {
        let rect = &end.rect;
        let middle = (rect.x + rect.width / 2, rect.y + rect.height / 2);
        let mut ports = Vec::new();
        for (at, x, y) in self.cells(rect) {
            let (x, y) = (x * GRID, y * GRID);
            let inner_x = x > rect.x && x < rect.right();
            let inner_y = y > rect.y && y < rect.bottom();
            let away = |a: i32, b: i32| (a - b).unsigned_abs() / GRID.unsigned_abs() * OFF_MIDDLE;
            // The head of a frame is not a side for a line.
            let low = !end.frame || y > rect.y + 2 * GRID;
            if x == rect.right() && inner_y && low {
                ports.push((at, 0, away(y, middle.1)));
            } else if x == rect.x && inner_y && low {
                ports.push((at, 2, away(y, middle.1)));
            } else if y == rect.bottom() && inner_x {
                ports.push((at, 1, away(x, middle.0)));
            } else if y == rect.y && inner_x {
                ports.push((at, 3, away(x, middle.0)));
            }
        }
        ports
    }

    /// The frames that hold none of the two ends.
    fn foreign(&self, from: &End, to: &End) -> u32 {
        let holds = |frame: &Rect, end: &End| {
            frame.has(end.rect.x, end.rect.y) && frame.has(end.rect.right(), end.rect.bottom())
        };
        let frames = self.frames.iter().take(32).enumerate();
        let foreign = frames.filter(|(_, own)| !holds(own, from) && !holds(own, to));
        foreign.fold(0, |all, (at, _)| all | 1 << at)
    }

    /// The step from a point in a direction, as its lower end and its axis.
    fn edge(&self, at: usize, direction: usize) -> Option<(usize, usize, usize)> {
        let columns = usize::try_from(self.columns).ok()?;
        let x = i32::try_from(at % columns).ok()?;
        let y = i32::try_from(at / columns).ok()?;
        let (dx, dy) = STEPS[direction];
        let next = self.at(x + dx, y + dy)?;
        Some((next, at.min(next), direction % 2))
    }

    /// The points of the best route, from the first box to the second.
    pub(super) fn route(&mut self, from: &End, to: &End) -> Option<Vec<(i32, i32)>> {
        let mut search = std::mem::take(&mut self.search);
        let is_short = self.quiet && self.direct;
        search.is_direct = self.direct;
        let mut found = self.find(&mut search, from, to, is_short.then_some(ENOUGH));
        if found.is_none() && is_short {
            search.clear();
            found = self.find(&mut search, from, to, None);
        }
        let points = found.map(|state| self.points(&search, state, to.number));
        search.clear();
        self.search = search;
        points.map(|points| self.corners(&points))
    }

    /// Only the ends and the corners of a route, in points of the picture.
    fn corners(&self, points: &[usize]) -> Vec<(i32, i32)> {
        let columns = usize::try_from(self.columns).unwrap_or(1);
        let place = |at: usize| {
            let value = |n: usize| i32::try_from(n).unwrap_or(0) * GRID;
            (value(at % columns), value(at / columns))
        };
        let mut out: Vec<(i32, i32)> = Vec::new();
        for &at in points {
            let point = place(at);
            if let [.., a, b] = out[..]
                && ((a.0 == b.0 && b.0 == point.0) || (a.1 == b.1 && b.1 == point.1))
            {
                out.pop();
            }
            out.push(point);
        }
        out
    }
}
