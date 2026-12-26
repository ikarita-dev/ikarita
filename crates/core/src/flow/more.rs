//! The helpers that the picture has room for (33c): the ones that the most
//! parts use, then `+N more`. The view Change shows each changed one, and
//! each end of a new or removed line.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use ikarita_model::StableName;

use super::source::joined;
use super::{Column, Flow, FlowBox};
use crate::request::{Changed, More};

/// The most rows under the way in, with the row `+N more`.
const MOST: usize = 12;

/// The helpers with no box, and what the last row says. A changed one, or
/// one of the `ends` of the changed lines, always has a box: it takes the place of the last one with no change, and when all
/// the places have a changed one, the list is longer.
pub(super) fn hidden(
    flow: &Flow,
    boxes: &[FlowBox],
    changed: Option<&Changed>,
    ends: &BTreeSet<StableName>,
) -> (BTreeSet<StableName>, More) {
    let is_helper = |item: &&FlowBox| item.column == Column::Helper && !item.removed;
    let helpers: Vec<&FlowBox> = boxes.iter().filter(is_helper).collect();
    if helpers.len() <= MOST {
        return (BTreeSet::new(), More::default());
    }
    let is_changed = |all: &Changed, item: &FlowBox| {
        // The files of a box with no folder of its own are in `homes`.
        let has = |name: &StableName| {
            let file = name.as_str().strip_prefix("file:");
            all.part(name) || file.is_some_and(|path| all.path(path))
        };
        let own = |(part, home): (&StableName, &StableName)| *home == item.part && has(part);
        all.path(&joined(&flow.source, &item.name)) || flow.homes.iter().any(own)
    };
    let mut order: Vec<&FlowBox> = helpers;
    let is_kept = |item: &FlowBox| {
        changed.is_some_and(|all| ends.contains(&item.part) || is_changed(all, item))
    };
    order.sort_by_key(|item| (!is_kept(item), Reverse(item.users()), item.name.as_str()));
    let kept = order.iter().filter(|item| is_kept(item)).count();
    let left = order.split_off(kept.max(MOST - 1).min(order.len()));
    let more = More {
        count: left.len(),
        changed: 0,
    };
    (left.iter().map(|item| item.part.clone()).collect(), more)
}
