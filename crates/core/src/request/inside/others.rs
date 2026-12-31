//! The many packages of one folder that use the open one (33i, "Go"): the
//! ones that use it the least are one box, the folder that holds them.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use super::files::Files;
use super::outside::Group;
use crate::request::Item;
use crate::request::numbers::count;

/// The most rows at the left: with more of them, the words are too small.
const MOST: usize = 16;

impl Files<'_> {
    /// Joins the callers beside the open package when there are too many.
    pub(super) fn join_callers_beside(&self, groups: &mut BTreeMap<usize, Group>) {
        let Some(&holder) = self.index.chains[self.open].iter().rev().nth(1) else {
            return;
        };
        if !self.is_go() || holder == self.app || groups.contains_key(&holder) {
            return;
        }
        let left = groups.iter().filter(|(_, group)| group.is_left(true));
        let left: Vec<(usize, &Group)> = left.map(|(at, group)| (*at, group)).collect();
        if left.len() <= MOST {
            return;
        }
        let (mut beside, others): (Vec<_>, Vec<_>) = left
            .into_iter()
            .partition(|(at, group)| !group.first && self.index.chains[*at].contains(&holder));
        beside.sort_by_key(|(at, group)| (Reverse(group.callers.len()), *at));
        // One row is for the box of the others.
        let room = MOST.saturating_sub(others.len() + 1);
        let rest: Vec<usize> = beside.iter().skip(room).map(|(at, _)| *at).collect();
        if rest.len() < 2 {
            return;
        }
        let callers = rest.iter().filter_map(|at| groups.remove(at));
        let callers = callers.flat_map(|group| group.callers).collect();
        let all = groups.entry(holder).or_default();
        all.callers = callers;
        all.joined = rest.len();
    }

    /// The row of these packages: `modules/`, `32 more packages use it`.
    pub(super) fn others_row(&self, at: usize, group: &Group) -> Item {
        let number = count(group.joined, "package uses", "packages use");
        let number = number.replacen(' ', " more ", 1);
        self.small(at, self.path(at), Some(format!("{number} it")))
    }
}
