//! The used end of a fact "uses" (03a): a part of the same reader, or the
//! shared name of a part of another one.

use crate::{Kind, Place, SharedNameType, StableName};

/// The `to` or the `toName` of a `UsesFact`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum UsesTarget {
    /// `to`: a part of the same reader.
    Part(StableName),
    /// `toName`: the shared name of a part of a different reader.
    Shared(SharedName),
}

/// A shared name in a `UsesFact` (03a, D78).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SharedName {
    pub name_type: SharedNameType,
    pub kind: Kind,
    pub name: String,
}

/// A shared name on a part, with the place that declares it (03a).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PartSharedName {
    pub name_type: SharedNameType,
    pub kind: Kind,
    pub name: String,
    pub place: Place,
}
