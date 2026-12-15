//! The budget of paths of one file (04c, "The budget of paths"): the
//! reader keeps at most `PATHS` code facts of one file, over all its
//! scopes. A hostile file with very many different paths then keeps a
//! small, fixed part of them, and the map says that the file is not
//! complete (D163).

use std::cell::Cell;

/// The most code facts of one file: its different paths, its different
/// `use` paths with their alias, and its binding calls. The largest real
/// file of 55 131 Rust files of public crates has 3 120 (generated
/// bindings); a file of this repository has at most 59 (measured on
/// 2026-12-15).
pub(crate) const PATHS: usize = 10_000;

/// The entry of a file over the budget (04c, 04d).
pub(crate) const OVER_PATHS: &str = "Rust files with paths over the limit of the map";

/// What is left of the budget of paths of one file.
#[derive(Debug)]
pub(crate) struct PathBudget {
    left: Cell<usize>,
    spent: Cell<bool>,
}

impl PathBudget {
    /// The full budget of one file.
    pub(crate) fn new() -> Self {
        Self::of(PATHS)
    }

    /// A budget of this size, for the tests.
    pub(crate) fn of(size: usize) -> Self {
        PathBudget {
            left: Cell::new(size),
            spent: Cell::new(false),
        }
    }

    /// Takes one code fact from the budget: false when the budget is at
    /// its end, and the fact is not kept.
    pub(crate) fn take(&self) -> bool {
        match self.left.get() {
            0 => {
                self.spent.set(true);
                false
            }
            left => {
                self.left.set(left - 1);
                true
            }
        }
    }

    /// True when a code fact of the file was not kept.
    pub(crate) fn is_spent(&self) -> bool {
        self.spent.get()
    }
}
