//! The replies that the tool keeps from one run to the next (03e, "The kept
//! replies"; D1104), as the runner sees them: this crate writes no file.

use std::fmt::Debug;
use std::path::Path;

use ikarita_model::{Give, ParseUnit, ReaderId};

/// The SHA-256 of the bytes of a file that a child parsed.
pub type Source = [u8; 32];

/// Gives the shelf of each reader.
pub trait Shelves: Debug + Send + Sync {
    /// The shelf of the reader; none when this run keeps no reply.
    fn of(&self, reader: ReaderId) -> Option<Box<dyn Shelf>>;
}

/// The kept replies of one reader. The drop of the shelf keeps the new ones.
pub trait Shelf: Send + Sync {
    /// Gives each reply that was kept for the same request and for the bytes
    /// that its file has now, and returns the numbers of the other units, in
    /// their order.
    fn find(&self, root: &Path, units: &[ParseUnit], give: &Give) -> Vec<usize>;

    /// Keeps the reply of a child to the unit, for the bytes that the child
    /// read.
    fn keep(&self, unit: &ParseUnit, source: &Source, reply: &[u8]);
}
