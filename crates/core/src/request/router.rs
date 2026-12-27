//! The route of each line of the picture of a request (33b, "The lines"):
//! on the grid, from the side of one box to the side of another, never
//! through a box, a head or a row. Whole numbers only, and one order of the
//! steps with the same cost: the same picture gives the same routes.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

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
/// A port away from the middle of its side costs a little.
const OFF_MIDDLE: u32 = 1;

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
        // For each goal: the direction of the last step, into the box.
        let count = self.blocked.len() * 4;
        let mut goals = vec![u32::MAX; count];
        for (at, out, off) in self.ports(to) {
            goals[at * 4 + (out + 2) % 4] = off;
        }
        let mut best = vec![u32::MAX; count];
        let mut before = vec![usize::MAX; count];
        let mut heap = BinaryHeap::new();
        let inside = |rect: &Rect, at: usize| {
            let columns = usize::try_from(self.columns).unwrap_or(1);
            let x = i32::try_from(at % columns).unwrap_or(0) * GRID;
            let y = i32::try_from(at / columns).unwrap_or(0) * GRID;
            rect.has(x, y)
        };
        // The least cost from a point to the second box.
        let left = |at: usize| {
            if !self.direct {
                return 0;
            }
            let columns = usize::try_from(self.columns).unwrap_or(1);
            let x = i32::try_from(at % columns).unwrap_or(0) * GRID;
            let y = i32::try_from(at / columns).unwrap_or(0) * GRID;
            let away = |value: i32, low: i32, high: i32| (low - value).max(value - high).max(0);
            let far = away(x, to.rect.x, to.rect.right()) + away(y, to.rect.y, to.rect.bottom());
            far.unsigned_abs() / GRID.unsigned_abs() * STEP
        };
        for (at, out, off) in self.ports(from) {
            let state = at * 4 + out;
            best[state] = off;
            heap.push(Reverse((off + left(at), off, state)));
        }
        let mut found = None;
        while let Some(Reverse((least_cost, cost, state))) = heap.pop() {
            if cost > best[state] {
                continue;
            }
            let (at, direction) = (state / 4, state % 4);
            let off = goals[state];
            if off != u32::MAX && before[state] != usize::MAX {
                let total = cost + off;
                if found.is_none_or(|(least, _)| total < least) {
                    found = Some((total, state));
                }
                continue;
            }
            if found.is_some_and(|(least, _)| least_cost >= least) {
                break;
            }
            let start = before[state] == usize::MAX;
            for turn in [0, 1, 3] {
                if start && turn != 0 {
                    continue;
                }
                let next_direction = (direction + turn) % 4;
                let Some((next, low, axis)) = self.edge(at, next_direction) else {
                    continue;
                };
                let state_next = next * 4 + next_direction;
                let goal = goals[state_next] != u32::MAX;
                // A line never passes through its own boxes either.
                if !goal
                    && (self.blocked[next] || inside(&from.rect, next) || inside(&to.rect, next))
                {
                    continue;
                }
                let mut price = cost + STEP + if turn == 0 { 0 } else { CORNER };
                if self.border[next] && !goal {
                    price += BORDER;
                    // The step before was on the border too: the line would
                    // look like the border.
                    if self.border[at] {
                        price += ON_BORDER;
                    }
                }
                if self.avoided[next] {
                    price += AVOIDED;
                }
                if self.near[next] && !goal {
                    price += NEAR;
                }
                price += match self.used[axis][low] {
                    Used::To(box_of) if box_of == to.number => BESIDE_SAME,
                    Used::No if self.crosses(next, axis) => CROSSING,
                    Used::No => 0,
                    _ => ON_LINE,
                };
                if price < best[state_next] {
                    best[state_next] = price;
                    before[state_next] = state;
                    heap.push(Reverse((price + left(next), price, state_next)));
                }
            }
        }
        let (_, mut state) = found?;
        let mut points = Vec::new();
        loop {
            points.push(state / 4);
            if before[state] == usize::MAX {
                break;
            }
            let (low, axis) = (points[points.len() - 1], state % 2);
            state = before[state];
            let edge = low.min(state / 4);
            self.used[axis][edge] = self.used[axis][edge].and(to.number);
        }
        points.reverse();
        Some(self.corners(&points))
    }

    /// True when a line of the other axis passes the point.
    fn crosses(&self, at: usize, axis: usize) -> bool {
        let other = 1 - axis;
        let back = if other == 0 {
            1
        } else {
            usize::try_from(self.columns).unwrap_or(1)
        };
        let is_used = |at: usize| self.used[other][at] != Used::No;
        is_used(at) && at.checked_sub(back).is_some_and(is_used)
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
