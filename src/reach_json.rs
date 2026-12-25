//! The routes that reach each file (33b) and the way of each address (35a), in a snapshot (14a, "The top level"): the JSON form of the core data.

use ikarita_core::{Reach, Reached, WayUse};

/// One row for each file: its path and the runs of the numbers of its
/// routes. A list and not an object: the edits of the page that leaves the
/// computer (D780) would name the removed keys, thus the hidden files.
pub type ReachData<'a> = Vec<(&'a str, [Vec<u32>; 2])>;

/// `[app, ending, sentence]`: what the map does not follow in an App, for
/// the code whose paths have this ending (33a).
#[must_use]
pub fn not_followed_data(reach: &Reach) -> Vec<(&str, &str, &str)> {
    let all = reach.not_followed.iter();
    all.map(|item| (item.app.as_str(), &*item.ending, &*item.text))
        .collect()
}

/// The files that a route reaches: the numbers of the routes that are sure,
/// then of the ones that are approximate, each as the first and the last
/// number of each run.
#[must_use]
pub fn reach_data(reach: &Reach) -> ReachData<'_> {
    let files = reach.files.iter();
    files
        .map(|(path, reached)| (path.as_str(), both(reached)))
        .collect()
}

/// The first and the last number of each run.
fn runs(numbers: &[u32]) -> Vec<u32> {
    let mut runs: Vec<u32> = Vec::new();
    for number in numbers {
        match runs.last_mut() {
            Some(last) if *last + 1 == *number => *last = *number,
            _ => runs.extend([*number, *number]),
        }
    }
    runs
}

fn both(reached: &Reached) -> [Vec<u32>; 2] {
    [runs(&reached.sure), runs(&reached.approximate)]
}

/// `[line, kind, name, sure, approximate]`: what a function does at a line
/// and for which routes. The name is a table, a page or a stable name; it is empty
/// for a query whose table the code does not name. No value of a query.
type UseData<'a> = (u32, &'static str, &'a str, Vec<u32>, Vec<u32>);

/// `[name, line, routes that it answers, uses]`.
type FunctionData<'a> = (&'a str, u32, Vec<u32>, Vec<UseData<'a>>);

/// One row for each file: its path, `[line, routes]` for each line that
/// sends routes to the code, its functions, and the routes that it only
/// joins: first the ones that come in there. A list, as `ReachData`.
pub type WayData<'a> = (
    &'a str,
    Vec<(u32, Vec<u32>)>,
    Vec<FunctionData<'a>>,
    [Vec<u32>; 2],
);

#[must_use]
pub fn ways_data(reach: &Reach) -> Vec<WayData<'_>> {
    let files = reach.ways.iter();
    files
        .map(|(path, file)| {
            let routes = file.routes.iter().map(|(line, own)| (*line, runs(own)));
            let functions = file.functions.iter().map(|((line, name), own)| {
                let uses = own.uses.iter().map(|((line, what), reached)| {
                    let (kind, name) = match what {
                        WayUse::Reads(table) => ("reads", table.as_str()),
                        WayUse::Writes(table) => ("writes", table.as_str()),
                        WayUse::Open => ("open", ""),
                        WayUse::Shows(page) => ("shows", page.as_str()),
                        WayUse::Calls(service) => ("calls", service.as_str()),
                    };
                    let [sure, approximate] = both(reached);
                    (*line, kind, name, sure, approximate)
                });
                (name.as_str(), *line, runs(&own.answers), uses.collect())
            });
            let joins = [runs(&file.way_in), runs(&file.through)];
            (path.as_str(), routes.collect(), functions.collect(), joins)
        })
        .collect()
}
