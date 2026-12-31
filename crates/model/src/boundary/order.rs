//! The order of the lists of the reader boundary (03a).

use std::cmp::Ordering;

use super::{Facts, PartFact, PartSharedName, SharedName, UsesFact, UsesTarget};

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

impl PartFact {
    /// Puts each list of the part in the order of 03a, with no equal
    /// items.
    pub fn sort(&mut self) {
        sort_unique(&mut self.outputs);
        sort_unique(&mut self.stations);
        sort_unique(&mut self.facts);
        sort_unique(&mut self.tags);
        sort_unique(&mut self.entry_points);
        sort_unique(&mut self.pages);
        sort_unique(&mut self.own_files);
        sort_unique(&mut self.shared_names);
        sort_unique(&mut self.left_out);
    }
}

impl Facts {
    /// Puts each list in the order of 03a. It removes only equal items:
    /// keeping the lowest line for each (from, to or toName, fact, file)
    /// is a rule of the reader (02b), not of this sort. Two parts with the
    /// same stable name both stay, so that `check_unique_names` can still
    /// find them.
    pub fn sort(&mut self) {
        for part in &mut self.parts {
            part.sort();
        }
        self.parts.sort_by(|a, b| a.name.cmp(&b.name));
        sort_unique(&mut self.uses);
        sort_unique(&mut self.not_owned);
        sort_unique(&mut self.left);
        sort_unique(&mut self.not_looked_for);
        sort_unique(&mut self.served);
        sort_unique(&mut self.packages);
        sort_unique(&mut self.variables);
        sort_unique(&mut self.tables);
        sort_unique(&mut self.model_tables);
        sort_unique(&mut self.unread_routes);
        sort_unique(&mut self.test_helpers);
        sort_unique(&mut self.schemas);
        sort_unique(&mut self.only_types);
        sort_unique(&mut self.open_queries);
        sort_unique(&mut self.tables_made);
        sort_unique(&mut self.all_tables);
        sort_unique(&mut self.sign_ins);
        sort_unique(&mut self.functions_to);
        sort_unique(&mut self.functions);
        sort_unique(&mut self.runs);
        sort_unique(&mut self.mains);
        sort_unique(&mut self.addresses);
        sort_unique(&mut self.path_calls);
        sort_unique(&mut self.routes);
        sort_unique(&mut self.var_addresses);
        sort_unique(&mut self.joins);
        sort_unique(&mut self.hosts);
        sort_unique(&mut self.folder_words);
        sort_unique(&mut self.inside);
        sort_unique(&mut self.local_calls);
        sort_unique(&mut self.listens);
        sort_unique(&mut self.reads);
        sort_unique(&mut self.shown);
        sort_unique(&mut self.starts);
        sort_unique(&mut self.not_followed);
        sort_unique(&mut self.ways_in);
        sort_unique(&mut self.steps);
        sort_unique(&mut self.unread);
    }
}

fn sort_unique<T: Ord>(list: &mut Vec<T>) {
    list.sort();
    list.dedup();
}
