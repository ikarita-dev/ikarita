//! The lines of each level of one map (07b, "How a relation shows on a
//! level", D50), and the boxes that they need.
//!
//! A relation shows only on level 1 and on the levels of the parts that
//! contain one of its ends, so each relation is visited one time, with
//! the chains of its two ends: the work grows with the relations times
//! the depth of the tree, not with the number of levels.

use std::collections::{BTreeMap, HashMap};

use ikarita_model::Role;

use super::Band;
use super::index::Index;

/// The lines of one level of one map: for each pair of boxes (from, to),
/// the numbers of the relations behind the line, in the order of the
/// relations (by `from`, then `to`).
pub(crate) type Lines = BTreeMap<(usize, usize), Vec<usize>>;

/// The lines of each level of the map, by the open part (`None` for
/// level 1). A level with no line has no item.
pub(crate) fn lines_by_level(index: &Index) -> HashMap<Option<usize>, Lines> {
    let mut levels: HashMap<Option<usize>, Lines> = HashMap::new();
    for (number, relation) in index.map.relations.iter().enumerate() {
        let (Some(from), Some(to)) = (index.find(&relation.from), index.find(&relation.to)) else {
            continue;
        };
        let is_folder = |at: usize| index.is_folder(at);
        for (open, pair) in shown(&index.chains[from], &index.chains[to], is_folder) {
            levels
                .entry(open)
                .or_default()
                .entry(pair)
                .or_default()
                .push(number);
        }
    }
    levels
}

/// Each level where the relation (a, b) gives a line, with the pair of
/// boxes: box(a) and box(b) of 07b and 20a. `ca` and `cb` are the chains of
/// a and b from level 1, the folders that hold them first. An outside box
/// is never a folder: it is the part of level 1 of its chain (20a, D252).
fn shown(
    ca: &[usize],
    cb: &[usize],
    is_folder: impl Fn(usize) -> bool,
) -> Vec<(Option<usize>, (usize, usize))> {
    let mut shown = Vec::new();
    let (Some(&top_a), Some(&top_b)) = (ca.first(), cb.first()) else {
        return shown;
    };
    let outside = |chain: &[usize], at: usize| -> usize {
        if is_folder(chain[at]) {
            chain
                .iter()
                .copied()
                .find(|&node| !is_folder(node))
                .unwrap_or(chain[at])
        } else {
            chain[at]
        }
    };
    if top_a != top_b {
        shown.push((None, (top_a, top_b)));
    }
    // c: the number of parts that contain both ends, or are one of them.
    let common = ca.iter().zip(cb).take_while(|(x, y)| x == y).count();
    // The levels of the parts that contain a. The box of a is inside.
    for i in 0..ca.len().saturating_sub(1) {
        let box_a = ca[i + 1];
        let box_b = if i < common {
            // The open part also contains b, or is b.
            match cb.get(i + 1) {
                Some(&inside) => inside,
                None => continue,
            }
        } else if common == cb.len() {
            // b contains the open part: it has no box.
            continue;
        } else {
            // b is outside: the part of its chain below the deepest part
            // that contains both, or its part of level 1 for a folder.
            outside(cb, common)
        };
        if box_a != box_b {
            shown.push((Some(ca[i]), (box_a, box_b)));
        }
    }
    // The levels of the parts that contain b and not a. The box of b is
    // inside, the box of a outside.
    if common < ca.len() {
        for j in common..cb.len().saturating_sub(1) {
            shown.push((Some(cb[j]), (outside(ca, common), cb[j + 1])));
        }
    }
    shown
}

/// The boxes of one level of one map (07b, "The boxes and lines of one
/// map"): each part of the level, then each outside end of a line. Sorted
/// by part number, so by stable name.
pub(crate) fn boxes(index: &Index, open: Option<usize>, lines: &Lines) -> Vec<(usize, Band)> {
    let mut boxes: BTreeMap<usize, Band> = BTreeMap::new();
    for &at in index.inside(open) {
        let band = if index.is_code(at) {
            Band::Code
        } else if index.part(at).role == Role::Job {
            Band::Job
        } else {
            Band::Store
        };
        boxes.insert(at, band);
    }
    let inside = |at: usize| index.parent[at] == open;
    for &(from, to) in lines.keys() {
        if !inside(from) {
            boxes.insert(from, Band::UsesLevel);
        }
        if !inside(to) {
            boxes.entry(to).or_insert(Band::UsedByLevel);
        }
    }
    boxes.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::shown as shown_with;

    fn shown(ca: &[usize], cb: &[usize]) -> Vec<(Option<usize>, (usize, usize))> {
        shown_with(ca, cb, |_| false)
    }

    #[test]
    fn a_relation_shows_on_the_levels_of_the_parts_that_contain_an_end() {
        // 0 contains 1, 1 contains 2; 3 is a part of level 1.
        assert_eq!(
            shown(&[0, 1, 2], &[3]),
            vec![(None, (0, 3)), (Some(0), (1, 3)), (Some(1), (2, 3))]
        );
        // Two modules of one crate: 0 > 1 > 2 and 0 > 4.
        assert_eq!(
            shown(&[0, 1, 2], &[0, 4]),
            vec![(Some(0), (1, 4)), (Some(1), (2, 4))]
        );
        // b contains the open part 1: no line on the level of 1.
        assert_eq!(shown(&[0, 1, 2], &[0]), vec![]);
        // b inside a: 0 > 1 and 0 > 1 > 2.
        assert_eq!(shown(&[0, 1], &[0, 1, 2]), vec![]);
        // Siblings inside the same box: no line on level 1 and level 0.
        assert_eq!(shown(&[0, 1, 2], &[0, 1, 5]), vec![(Some(1), (2, 5))]);
        // A part of level 1 to a module: the levels of the module's chain.
        assert_eq!(
            shown(&[3], &[0, 1, 2]),
            vec![(None, (3, 0)), (Some(0), (3, 1)), (Some(1), (3, 2))]
        );
    }

    #[test]
    fn an_outside_box_is_never_a_folder() {
        // Folders 10 (holds 11) and 20; parts 0 and 1 in 10 and 11, 2 in 20.
        let folder = |at: usize| at >= 10;
        // 0 > 5 uses 2: the picture of 10 shows 2, not 20.
        assert_eq!(
            shown_with(&[10, 0, 5], &[20, 2], folder),
            vec![
                (None, (10, 20)),
                (Some(10), (0, 2)),
                (Some(0), (5, 2)),
                (Some(20), (0, 2)),
            ]
        );
        // In one folder: no line on the first picture.
        assert_eq!(
            shown_with(&[10, 0], &[10, 11, 1], folder),
            vec![(Some(10), (0, 11)), (Some(11), (0, 1))]
        );
    }
}
