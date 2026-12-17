//! The order of the lists of the reader boundary (03a).

use std::cmp::Ordering;

use super::{PartSharedName, SharedName, UsesFact, UsesTarget};

/// The order of the target of a `UsesFact` (03a): a stable name before
/// each shared name; the stable names in byte order; the shared names in
/// the order of `SharedName`.
impl Ord for UsesTarget {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (UsesTarget::Part(a), UsesTarget::Part(b)) => a.cmp(b),
            (UsesTarget::Part(_), UsesTarget::Shared(_)) => Ordering::Less,
            (UsesTarget::Shared(_), UsesTarget::Part(_)) => Ordering::Greater,
            (UsesTarget::Shared(a), UsesTarget::Shared(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for UsesTarget {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// By type, then by kind and name in byte order.
impl Ord for SharedName {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.name_type, &self.kind, &self.name).cmp(&(other.name_type, &other.kind, &other.name))
    }
}

impl PartialOrd for SharedName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The order of `uses` (03a): by `from`, then the target, then `fact` in
/// the order of its table in the spec, then the place (path, then line,
/// null first), then the name.
impl Ord for UsesFact {
    fn cmp(&self, other: &Self) -> Ordering {
        self.from
            .cmp(&other.from)
            .then_with(|| self.target.cmp(&other.target))
            .then_with(|| self.fact.cmp(&other.fact))
            .then_with(|| self.place.cmp(&other.place))
            .then_with(|| self.name.cmp(&other.name))
    }
}

impl PartialOrd for UsesFact {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The order of `sharedNames` (03a): by kind, name, place path and place line; the type decides last.
impl Ord for PartSharedName {
    fn cmp(&self, other: &Self) -> Ordering {
        (&self.kind, &self.name, &self.place, self.name_type).cmp(&(
            &other.kind,
            &other.name,
            &other.place,
            other.name_type,
        ))
    }
}

impl PartialOrd for PartSharedName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
