//! The rules between the rows of the catalog (21b, "The tests"): a test
//! of the crate runs them on the two files.

use super::{Catalog, PackageRow};
use crate::values::{Ecosystem, Role};

/// The kind words of an outside service (21b, "The words"). A target of
/// the role data has the word `<name> database`.
const OUTSIDE_WORDS: &[&str] = &[
    "payment service",
    "email service",
    "SMS service",
    "AI service",
    "object storage",
    "media service",
    "sign-in service",
    "backend service",
    "error tracking",
    "analytics service",
    "search service",
    "queue service",
    "job service",
    "message broker",
    "realtime service",
];

/// The npm packages that reach a data store of Cloudflare, or a schema
/// builder of several engines: no row may name them (21b, "The match").
const NO_ROW: &[&str] = &["@cloudflare", "drizzle-orm/d1", "drizzle-orm/sqlite-core"];

impl Catalog {
    /// The rules between the rows (21b, "The tests"): each problem, as a
    /// sentence. Empty for a good catalog.
    #[must_use]
    pub fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for (index, target) in self.targets.iter().enumerate() {
            if self.targets[..index]
                .iter()
                .any(|other| other.id == target.id)
            {
                problems.push(format!("targets.txt: the id {} is on two rows", target.id));
            }
            let good = match target.role {
                Role::Data => target.word.strip_suffix(" database") == Some(target.name),
                _ => OUTSIDE_WORDS.contains(&target.word),
            };
            if !good {
                problems.push(format!(
                    "targets.txt: the word {:?} of {} is not in the list of 21b",
                    target.word, target.id
                ));
            }
        }
        let key = |row: &PackageRow| {
            (
                row.ecosystem.as_str(),
                row.package,
                row.variant.is_none(),
                row.variant,
            )
        };
        for (index, row) in self.packages.iter().enumerate() {
            let name = format!("{} {}", row.ecosystem, row.package);
            if let Some(target) = row.target.filter(|id| self.target(id).is_none()) {
                problems.push(format!(
                    "packages.txt: the target {target} of {name} is not an id of targets.txt"
                ));
            }
            if index > 0 && key(&self.packages[index - 1]) >= key(row) {
                problems.push(format!("packages.txt: the row of {name} is out of order"));
            }
            let reaches =
                |no: &&str| row.package == *no || row.package.starts_with(&format!("{no}/"));
            if row.ecosystem == Ecosystem::Npm && NO_ROW.iter().any(reaches) {
                problems.push(format!(
                    "packages.txt: {name} reaches a data store of Cloudflare"
                ));
            }
        }
        for target in &self.targets {
            if !self
                .packages
                .iter()
                .any(|row| row.target == Some(target.id))
            {
                problems.push(format!(
                    "targets.txt: the target {} has no package row",
                    target.id
                ));
            }
        }
        problems
    }
}
