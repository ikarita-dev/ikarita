//! What the search of one route knows of each state (33b), and the states that
//! it still has to look at, the least cost first. The next route uses the
//! same memory: a picture has many lines, and each one looks at few states.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// No state before this one: the route starts here.
pub(super) const NONE: u32 = u32::MAX;

#[derive(Default)]
pub(super) struct Search {
    /// The cost of a goal: how far its port is from the middle.
    pub goals: Vec<u32>,
    pub best: Vec<u32>,
    pub before: Vec<u32>,
    /// The states to set back for the next route.
    touched: Vec<usize>,
    /// The states to look at, by their least cost: then the least cost until
    /// there, then the number of the state.
    queue: Vec<BinaryHeap<Reverse<(u32, u32)>>>,
    /// The same with `is_direct`: then the last one that the search found,
    /// which is the nearest to the box.
    stack: Vec<Vec<(u32, u32)>>,
    pub is_direct: bool,
    /// No entry of the queue is before this one.
    first: usize,
}

impl Search {
    pub(super) fn new(states: usize) -> Self {
        Search {
            goals: vec![u32::MAX; states],
            best: vec![u32::MAX; states],
            before: vec![NONE; states],
            ..Search::default()
        }
    }

    pub(super) fn goal(&mut self, state: usize, cost: u32) {
        self.goals[state] = cost;
        self.touched.push(state);
    }

    /// A way to a state with this cost, and the least cost of the route
    /// through it.
    pub(super) fn reach(&mut self, state: usize, cost: u32, before: u32, least: u32) {
        self.best[state] = cost;
        self.before[state] = before;
        self.touched.push(state);
        let at = least as usize;
        let Ok(state) = u32::try_from(state) else {
            return;
        };
        self.first = self.first.min(at);
        if self.is_direct {
            if at >= self.stack.len() {
                self.stack.resize_with(at + 1, Vec::new);
            }
            self.stack[at].push((cost, state));
        } else {
            if at >= self.queue.len() {
                self.queue.resize_with(at + 1, BinaryHeap::new);
            }
            self.queue[at].push(Reverse((cost, state)));
        }
    }

    /// The least cost of the route, the cost until here, and the state.
    pub(super) fn next(&mut self) -> Option<(u32, u32, usize)> {
        loop {
            let entry = if self.is_direct {
                self.stack.get_mut(self.first)?.pop()
            } else {
                let entry = self.queue.get_mut(self.first)?.pop();
                entry.map(|Reverse(entry)| entry)
            };
            if let Some((cost, state)) = entry {
                let least = u32::try_from(self.first).ok()?;
                return Some((least, cost, state as usize));
            }
            self.first += 1;
        }
    }

    pub(super) fn clear(&mut self) {
        for state in self.touched.drain(..) {
            self.goals[state] = u32::MAX;
            self.best[state] = u32::MAX;
            self.before[state] = NONE;
        }
        self.queue.iter_mut().for_each(BinaryHeap::clear);
        self.stack.iter_mut().for_each(Vec::clear);
        self.first = 0;
    }
}
