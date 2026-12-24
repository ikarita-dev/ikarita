//! The part of the boundary of a pattern (03c) that does not depend on
//! the syntax tree of a reader: what a pattern gives, one item that it
//! finds, and the budget that keeps its work linear on hostile input.
//! The unit and the trait of a pattern are in each reader, because each
//! reader has its own syntax tree.

use crate::map::{EntryPoint, NotLookedFor, Page, Place};
use crate::values::Interface;

/// What a pattern gives (03c, the column "Gives").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gives {
    /// Entry points of this interface type.
    Entry(Interface),
    /// Pages.
    Page,
}

/// One item that a pattern finds: its label and its place (03c).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct PatternItem {
    pub label: String,
    pub place: Place,
}

/// An item of a part, with the pattern identifier that the reader adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Listed {
    Entry(EntryPoint),
    Page(Page),
}

impl Gives {
    /// The item of a part for one item of the pattern `pattern`.
    #[must_use]
    pub fn listed(self, pattern: &str, item: PatternItem) -> Listed {
        match self {
            Gives::Entry(interface) => Listed::Entry(EntryPoint {
                page: None,
                interface,
                label: item.label,
                pattern: pattern.to_owned(),
                place: item.place,
            }),
            Gives::Page => Listed::Page(Page {
                label: item.label,
                pattern: pattern.to_owned(),
                place: item.place,
            }),
        }
    }
}

/// What a pattern finds in one unit: its items, and the entries of
/// `notLookedFor` of each case that it cannot read (04d, 05c).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PatternFound {
    pub items: Vec<PatternItem>,
    pub entries: Vec<NotLookedFor>,
}

impl PatternFound {
    /// Adds the entry with this text at this place.
    pub fn entry(&mut self, text: &str, place: Place) {
        self.entries.push(NotLookedFor {
            text: text.to_owned(),
            place: Some(place),
        });
    }
}

/// The work that one pattern may do on one unit (03c): its items, the
/// bytes of the labels that it makes, and the steps of its walks. A label
/// can repeat the text of a prefix or of a parent command, and a tree of
/// commands can reach one command by many paths, so hostile code could
/// make the work grow faster than the code. Real code stays far below the
/// budget. A pattern stops at the end of its budget, and the reader then
/// gives the entry of `entry`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Budget {
    items: usize,
    bytes: usize,
    steps: usize,
    spent: bool,
}

impl Budget {
    /// The most items of one pattern on one unit.
    pub const ITEMS: usize = 20_000;
    /// The most bytes of labels of one pattern on one unit: 2 MiB.
    pub const BYTES: usize = 2 << 20;
    /// The most steps of the walks of one pattern on one unit.
    pub const STEPS: usize = 1_000_000;

    #[must_use]
    pub fn new(items: usize, bytes: usize, steps: usize) -> Self {
        Budget {
            items,
            bytes,
            steps,
            spent: false,
        }
    }

    fn spend(left: &mut usize, cost: usize, spent: &mut bool) -> bool {
        match left.checked_sub(cost) {
            Some(rest) if !*spent => {
                *left = rest;
                true
            }
            _ => {
                *spent = true;
                false
            }
        }
    }

    /// Takes one item with a label of `bytes` bytes. False at the end of
    /// the budget: the pattern stops.
    pub fn item(&mut self, bytes: usize) -> bool {
        Self::spend(&mut self.items, 1, &mut self.spent)
            && Self::spend(&mut self.bytes, bytes, &mut self.spent)
    }

    /// Takes the bytes of a text that is not an item: a prefix, or the
    /// label of a parent command.
    pub fn bytes(&mut self, bytes: usize) -> bool {
        Self::spend(&mut self.bytes, bytes, &mut self.spent)
    }

    /// Takes `count` steps of a walk.
    pub fn steps(&mut self, count: usize) -> bool {
        Self::spend(&mut self.steps, count, &mut self.spent)
    }

    /// Stops the pattern: another budget of the same work is spent.
    pub fn stop(&mut self) {
        self.spent = true;
    }

    /// True when the pattern stopped at the end of the budget.
    #[must_use]
    pub fn is_spent(&self) -> bool {
        self.spent
    }

    /// The entry of a pattern that stopped at the end of its budget, at the
    /// place of the unit; `None` when it did not stop.
    #[must_use]
    pub fn entry(&self, pattern: &str, unit: Place) -> Option<NotLookedFor> {
        self.spent.then(|| NotLookedFor {
            text: over_the_limit(pattern),
            place: Some(unit),
        })
    }
}

impl Default for Budget {
    fn default() -> Self {
        Budget::new(Budget::ITEMS, Budget::BYTES, Budget::STEPS)
    }
}

/// The text of the entry of a pattern that stopped at the end of its
/// budget (03c): one fixed text for each pattern identifier.
#[must_use]
pub fn over_the_limit(pattern: &str) -> String {
    format!("entries of {pattern} over the limit of the map")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_stops_at_its_end_and_gives_its_entry() {
        let mut budget = Budget::new(2, 10, 3);
        assert_eq!(budget.entry("x", Place::file("a.rs")), None);
        assert!(budget.item(4));
        assert!(budget.bytes(5));
        assert!(budget.steps(3));
        assert!(!budget.is_spent());
        assert!(!budget.item(2));
        assert!(budget.is_spent());
        // Once spent, it stays spent.
        assert!(!budget.steps(0));
        assert_eq!(
            budget.entry("clap-command", Place::file("src/main.rs")),
            Some(NotLookedFor {
                text: "entries of clap-command over the limit of the map".to_owned(),
                place: Some(Place::file("src/main.rs")),
            })
        );
        let mut items = Budget::new(1, 100, 100);
        assert!(items.item(1));
        assert!(!items.item(1));
    }

    #[test]
    fn gives_makes_an_entry_point_or_a_page() {
        let item = PatternItem {
            label: "GET /x".to_owned(),
            place: Place::line("a.rs", 3),
        };
        let entry = Gives::Entry(Interface::Rest).listed("axum-route", item.clone());
        assert_eq!(
            entry,
            Listed::Entry(EntryPoint {
                page: None,
                interface: Interface::Rest,
                label: "GET /x".to_owned(),
                pattern: "axum-route".to_owned(),
                place: Place::line("a.rs", 3),
            })
        );
        let page = Gives::Page.listed("askama-template", item);
        assert!(matches!(page, Listed::Page(page) if page.pattern == "askama-template"));
    }
}
