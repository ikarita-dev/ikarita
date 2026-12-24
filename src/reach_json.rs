//! The routes that reach each file, in a snapshot (14a, "The pages to check"; 33b): the JSON form of the core data.

use ikarita_core::Reach;

/// One row for each file: its path and the runs of the numbers of its
/// routes. A list and not an object: the edits of the page that leaves the
/// computer (D780) would name the removed keys, thus the hidden files.
pub type ReachData<'a> = Vec<(&'a str, [Vec<u32>; 2])>;

/// The files that a route reaches: the numbers of the routes that are sure,
/// then of the ones that are approximate, each as the first and the last
/// number of each run.
#[must_use]
pub fn reach_data(reach: &Reach) -> ReachData<'_> {
    let runs = |numbers: &[u32]| {
        let mut runs: Vec<u32> = Vec::new();
        for number in numbers {
            match runs.last_mut() {
                Some(last) if *last + 1 == *number => *last = *number,
                _ => runs.extend([*number, *number]),
            }
        }
        runs
    };
    let files = reach.iter();
    files
        .map(|(path, reached)| {
            let both = [runs(&reached.sure), runs(&reached.approximate)];
            (path.as_str(), both)
        })
        .collect()
}
