//! The rules between the rows of the catalog (21b, 22b, "The tests"): a
//! test of the crate runs them on the three files.

use super::{Catalog, HostRow, PackageRow};
use crate::values::{Ecosystem, Role};

/// The kind words of an outside service (21b, "The words"; 22b adds the
/// four after `realtime service`, 32d the last one). A target of
/// the role data has the word `<name> database`.
const OUTSIDE_WORDS: &[&str] = &[
    "payment service",
    "email service",
    "e-mail server",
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
    "cloud service",
    "code hosting service",
    "bot check service",
    "chat service",
    "experiment tracking",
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
            if row.ecosystem == Ecosystem::Rubygems && row.lib.is_none() {
                problems.push(format!(
                    "packages.txt: the row of {name} has no lib, the constant of the gem"
                ));
            }
            // An extension of PHP can have only functions, and no class.
            if row.ecosystem == Ecosystem::Packagist
                && row.lib.is_none()
                && !row.package.starts_with("ext-")
            {
                problems.push(format!(
                    "packages.txt: the row of {name} has no lib, the namespace of the package"
                ));
            }
            if row.ecosystem == Ecosystem::Pypi && row.lib.is_none() {
                problems.push(format!(
                    "packages.txt: the row of {name} has no lib, the name of the import"
                ));
            }
            if row.ecosystem == Ecosystem::Npm && NO_ROW.iter().any(reaches) {
                problems.push(format!(
                    "packages.txt: {name} reaches a data store of Cloudflare"
                ));
            }
        }
        let host_key = |row: &HostRow| (row.target.is_none(), row.target, row.host);
        for (index, row) in self.hosts.iter().enumerate() {
            if let Some(target) = row.target.filter(|id| self.target(id).is_none()) {
                problems.push(format!(
                    "hosts.txt: the target {target} of {} is not an id of targets.txt",
                    row.host
                ));
            }
            if index > 0 && host_key(&self.hosts[index - 1]) >= host_key(row) {
                problems.push(format!(
                    "hosts.txt: the row of {} is out of order",
                    row.host
                ));
            }
            if self.hosts[..index]
                .iter()
                .any(|other| other.host == row.host)
            {
                problems.push(format!("hosts.txt: the host {} is on two rows", row.host));
            }
        }
        for target in &self.targets {
            let named = self
                .packages
                .iter()
                .any(|row| row.target == Some(target.id))
                || self.hosts.iter().any(|row| row.target == Some(target.id));
            if !named {
                problems.push(format!(
                    "targets.txt: the target {} has no package row and no host row",
                    target.id
                ));
            }
        }
        problems
    }
}
