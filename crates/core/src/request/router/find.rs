//! The search of one route on the grid (33b).

use super::far::Far;
use super::search::{NONE, Search};
use super::{
    AVOIDED, BESIDE_SAME, BORDER, CORNER, CROSSING, End, FOREIGN, NEAR, ON_BORDER, ON_LINE, Router,
    STEP, Used,
};
use crate::request::shapes::{GRID, Rect};

/// How much more the way that is left counts for a quiet line, when the best
/// route needs too many steps.
const HURRY: u32 = 4;

impl Router {
    /// The last state of the best route; none when it needs more than `most`
    /// steps of the search. A quiet line with no such limit goes straight to
    /// its box.
    pub(super) fn find(
        &self,
        search: &mut Search,
        from: &End,
        to: &End,
        most: Option<usize>,
    ) -> Option<usize> {
        // For each goal: the direction of the last step, into the box.
        for (at, out, off) in self.ports(to) {
            search.goal(at * 4 + (out + 2) % 4, off);
        }
        let inside = |rect: &Rect, at: usize| {
            let columns = usize::try_from(self.columns).unwrap_or(1);
            let x = i32::try_from(at % columns).unwrap_or(0) * GRID;
            let y = i32::try_from(at / columns).unwrap_or(0) * GRID;
            rect.has(x, y)
        };
        let far = Far::new(self, &from.rect, &to.rect);
        let hurry = if self.quiet && most.is_none() {
            HURRY
        } else {
            1
        };
        let left = |state: usize| far.least(state / 4, state % 4) * hurry;
        for (at, out, off) in self.ports(from) {
            let state = at * 4 + out;
            search.reach(state, off, NONE, off + left(state));
        }
        let foreign = if self.closed {
            self.foreign(from, to)
        } else {
            0
        };
        let mut found = None;
        let mut steps = 0;
        while let Some((least_cost, cost, state)) = search.next() {
            steps += 1;
            if most.is_some_and(|most| steps > most) {
                return None;
            }
            if cost > search.best[state] {
                continue;
            }
            let (at, direction) = (state / 4, state % 4);
            let off = search.goals[state];
            let start = search.before[state] == NONE;
            let came = u32::try_from(state).unwrap_or(NONE);
            if off != u32::MAX && !start {
                let total = cost + off;
                if found.is_none_or(|(least, _)| total < least) {
                    found = Some((total, state));
                }
                continue;
            }
            if found.is_some_and(|(least, _)| least_cost >= least) {
                break;
            }
            for turn in [0, 1, 3] {
                if start && turn != 0 {
                    continue;
                }
                let next_direction = (direction + turn) % 4;
                let Some((next, low, axis)) = self.edge(at, next_direction) else {
                    continue;
                };
                let state_next = next * 4 + next_direction;
                let goal = search.goals[state_next] != u32::MAX;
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
                if self.holders[next] & foreign != 0 {
                    price += FOREIGN;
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
                if price < search.best[state_next] {
                    search.reach(state_next, price, came, price + left(state_next));
                }
            }
        }
        found.map(|(_, state)| state)
    }

    /// The points of a route to its last state. Its steps are now used.
    pub(super) fn points(&mut self, search: &Search, last: usize, number: usize) -> Vec<usize> {
        let mut state = last;
        let mut points = vec![state / 4];
        while search.before[state] != NONE {
            let (low, axis) = (state / 4, state % 2);
            state = search.before[state] as usize;
            let edge = low.min(state / 4);
            if !(self.quiet && self.is_long) {
                self.used[axis][edge] = self.used[axis][edge].and(number);
            }
            points.push(state / 4);
        }
        points.reverse();
        points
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
}
