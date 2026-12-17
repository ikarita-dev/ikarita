//! The prefixes of the names of the variables of a target (21a, 22b,
//! "The longest prefix").

use super::{Catalog, Target};

impl Target {
    /// The length of the longest prefix of the target that starts the
    /// name of a variable, if any.
    fn prefix_of(&self, variable: &str) -> Option<usize> {
        self.prefixes
            .iter()
            .filter(|prefix| variable.starts_with(*prefix))
            .map(|prefix| prefix.len())
            .max()
    }

    /// True when the name of a variable starts with a prefix of the target.
    #[must_use]
    pub fn has_prefix_of(&self, variable: &str) -> bool {
        self.prefix_of(variable).is_some()
    }
}

impl Catalog {
    /// True when the variable belongs to the target by its name: a prefix
    /// of the target starts it, and no other target has a longer prefix
    /// that starts it (22b, "The longest prefix").
    #[must_use]
    pub fn owns_by_name(&self, target: &Target, variable: &str) -> bool {
        let Some(length) = target.prefix_of(variable) else {
            return false;
        };
        self.targets
            .iter()
            .filter_map(|other| other.prefix_of(variable))
            .all(|other| other <= length)
    }
}
