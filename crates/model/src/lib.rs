//! The map data, its JSON form, the stable names and the types of the
//! reader boundary.

#![forbid(unsafe_code)]

mod check;
mod json;
mod map;
mod name;
mod path;
mod stable_name;
mod values;

pub use check::MapProblem;
pub use json::ReadError;
pub use map::{
    Description, EntryPoint, FORMAT, Fact, Found, Map, NotLookedFor, Page, Part, Place, Relation,
    Span, Text,
};
pub use name::NAME;
pub use path::is_relative_path;
pub use stable_name::{CrateKey, Folder, NameError, StableName};
pub use values::{
    FactKind, FactName, Interface, Kind, Output, Program, ReaderId, SharedNameType, StoreKind,
};

#[cfg(test)]
mod tests;
