//! What a pattern takes from one file (04b, "The memory of the reader";
//! 04d): a small summary that the reader takes while it holds the syntax
//! tree of the file for the walk. The pattern then finds its items from
//! the summaries of the files in the order of the unit, with the budget
//! of the crate, and gets the same result as from the trees.

use ikarita_model::{Budget, NotLookedFor, PatternFound, PatternItem};

use super::clap::Item;
use crate::code::CodePath;

/// What a pattern takes from one file, in the order of the file.
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) enum Summary {
    /// The steps of the budget, and what each step gives.
    Steps(Vec<Step>),
    /// The structs and the enums of the file, for `clap-command`.
    Clap(Vec<Item>),
}

/// One step of a pattern in one file.
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) enum Step {
    /// The bytes of a text that is not an item, for example a prefix.
    Bytes(usize),
    /// One item: its label costs one item and its bytes.
    Item(PatternItem),
    /// An entry of a case that the pattern cannot read.
    Entry(NotLookedFor),
    /// The path of the handler of the item before it (D365); it costs
    /// nothing.
    Handler(CodePath),
    /// The pattern stopped here with a budget of its own for the file. The
    /// budget of the crate is never larger, so it ends here too, or before.
    End,
}

impl Summary {
    /// The summary of a pattern that gives items only, no entry: each
    /// item in the order of the file, and the end when its budget ended in
    /// the file.
    pub(crate) fn of_items(found: PatternFound, budget: &Budget) -> Self {
        let mut steps: Vec<Step> = found.items.into_iter().map(Step::Item).collect();
        if budget.is_spent() {
            steps.push(Step::End);
        }
        Summary::Steps(steps)
    }
}

/// The handler path of each item that has one: the index of the item,
/// and the path (D365).
pub(crate) type Handlers = Vec<(usize, CodePath)>;

/// The items and the entries of a pattern from the steps of each file, in
/// the order of the unit. It stops at the end of the budget, as the
/// pattern stops on the trees.
pub(crate) fn replay(summaries: Vec<Summary>, budget: &mut Budget) -> PatternFound {
    replay_with_handlers(summaries, budget).0
}

/// As `replay`, with the handler path of each item that has one: the
/// index of the item, and the path.
pub(crate) fn replay_with_handlers(
    summaries: Vec<Summary>,
    budget: &mut Budget,
) -> (PatternFound, Handlers) {
    let mut found = PatternFound::default();
    let mut handlers = Vec::new();
    // True when the last item step was taken: its handler is kept.
    let mut last_taken = false;
    for summary in summaries {
        let Summary::Steps(steps) = summary else {
            continue;
        };
        for step in steps {
            let taken = match step {
                Step::Bytes(bytes) => budget.bytes(bytes),
                Step::Item(item) => {
                    let taken = budget.item(item.label.len());
                    if taken {
                        found.items.push(item);
                    }
                    last_taken = taken;
                    taken
                }
                Step::Handler(path) => {
                    if last_taken && let Some(at) = found.items.len().checked_sub(1) {
                        handlers.push((at, path));
                    }
                    true
                }
                Step::Entry(entry) => {
                    found.entries.push(entry);
                    true
                }
                Step::End => budget.bytes(usize::MAX),
            };
            if !taken {
                return (found, handlers);
            }
        }
    }
    (found, handlers)
}
