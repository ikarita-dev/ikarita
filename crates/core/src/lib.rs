//! From the facts of the readers to the map data, the levels, the change, the impact, the places and the pages of the committed map.

#![forbid(unsafe_code)]

mod check;
mod describe;
mod error;
mod hash;
mod merge;
mod run;
mod sentence;
mod source;

pub use error::CoreError;
pub use run::{ReaderFacts, run_readers};
pub use source::{DiskFiles, FileBytes};

#[cfg(test)]
mod tests;
