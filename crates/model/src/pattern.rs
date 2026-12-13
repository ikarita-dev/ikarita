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
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

/// The work that one pattern may do on one unit: the bytes of the labels
/// that it makes and the steps of its walks. A label can repeat the text of
/// a prefix or of a parent command, and a tree of commands can reach one
/// command by many paths, so hostile code could make the work grow faster
/// than the code. Real code stays far below the budget; a pattern stops at
/// its end and gives what it found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Budget {
    left: usize,
}

impl Budget {
    /// The budget of one pattern on one unit: 16 MiB of labels and steps.
    pub const UNIT: usize = 16 << 20;

    #[must_use]
    pub fn new(units: usize) -> Self {
        Budget { left: units }
    }

    /// Takes `cost` from the budget. False when the budget is at its end:
    /// the pattern stops.
    pub fn take(&mut self, cost: usize) -> bool {
        match self.left.checked_sub(cost.max(1)) {
            Some(left) => {
                self.left = left;
                true
            }
            None => {
                self.left = 0;
                false
            }
        }
    }
}

impl Default for Budget {
    fn default() -> Self {
        Budget::new(Budget::UNIT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_stops_at_its_end() {
        let mut budget = Budget::new(10);
        assert!(budget.take(4));
        assert!(budget.take(0));
        assert!(budget.take(5));
        assert!(!budget.take(1));
        assert!(!budget.take(1));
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
