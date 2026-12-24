//! The catalog of known packages (21b, D273 to D275): the one table that
//! maps a package of npm, crates.io or Go modules, or the host of an
//! address (22b, D303), to an outside service or a database engine. It is
//! data, not code: three text files of this crate, parsed once at the
//! first use. Each reader and the core use this table.

use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

use crate::values::{Ecosystem, Role};

/// The text of `catalog/targets.txt`.
pub(crate) const TARGETS: &str = include_str!("../catalog/targets.txt");

/// The text of `catalog/packages.txt`.
pub(crate) const PACKAGES_FILE: &str = include_str!("../catalog/packages.txt");

/// The text of `catalog/hosts.txt`.
pub(crate) const HOSTS_FILE: &str = include_str!("../catalog/hosts.txt");

/// One target: an outside service or a database engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// The key of the stable name: lowercase letters, digits and `-`.
    pub id: &'static str,
    /// `outside` or `data`.
    pub role: Role,
    /// The label of the box (`Stripe`).
    pub name: &'static str,
    /// The kind word of the box (`payment service`).
    pub word: &'static str,
    /// The starts of the names of the variables that belong to it.
    pub prefixes: Vec<&'static str>,
}

/// One row of `packages.txt`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageRow {
    pub ecosystem: Ecosystem,
    /// A package, a scope, a package with a subpath, or a Go family.
    pub package: &'static str,
    /// A feature of a crate, or a Prisma provider.
    pub variant: Option<&'static str>,
    /// The name of the library of a crate in the code, when it is not the
    /// package name with `-` changed to `_`; for a gem, its constant
    /// (`Aws::S3`, 27c).
    pub lib: Option<&'static str>,
    /// The id of the target, or `None` for a database library that names
    /// no engine by itself.
    pub target: Option<&'static str>,
}

/// The parsed catalog.
#[derive(Debug)]
pub struct Catalog {
    targets: Vec<Target>,
    packages: Vec<PackageRow>,
    /// The rows of each ecosystem and package, in file order.
    by_package: HashMap<(Ecosystem, &'static str), Vec<usize>>,
    hosts: Vec<HostRow>,
}

/// A row that does not have the form of 21b.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogError {
    pub file: &'static str,
    pub line: usize,
    pub message: String,
}

impl fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} line {}: {}",
            self.file, self.line, self.message
        )
    }
}

impl std::error::Error for CatalogError {}

/// The catalog of this crate, parsed at the first use. The test of the
/// crate proves that the three files parse.
///
/// # Panics
///
/// Never with the files of the crate: the tests parse them.
#[must_use]
pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(
        || match Catalog::parse(TARGETS, PACKAGES_FILE, HOSTS_FILE) {
            Ok(catalog) => catalog,
            Err(error) => panic!("the catalog of known packages: {error}"),
        },
    )
}

/// The rows of a text: each line that is not empty and not a comment, with
/// its number from 1 and its fields with no spaces around them.
pub(crate) fn rows(text: &'static str) -> impl Iterator<Item = (usize, Vec<&'static str>)> {
    text.lines().enumerate().filter_map(|(index, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (index + 1, line.split('|').map(str::trim).collect()))
    })
}

fn optional(field: &'static str) -> Option<&'static str> {
    (field != "-").then_some(field)
}

fn is_id(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_prefix(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

impl Catalog {
    /// Parses the three files. A row with a field of the wrong form is an
    /// error; the rules between rows are in `check`.
    ///
    /// # Errors
    ///
    /// The first row that does not have the form of 21b or 22b.
    pub fn parse(
        targets: &'static str,
        packages: &'static str,
        hosts: &'static str,
    ) -> Result<Self, CatalogError> {
        let error = |file, line, message: String| CatalogError {
            file,
            line,
            message,
        };
        let mut catalog = Catalog {
            targets: Vec::new(),
            packages: Vec::new(),
            by_package: HashMap::new(),
            hosts: hosts::parse(hosts)?,
        };
        for (line, fields) in rows(targets) {
            let file = "targets.txt";
            let [id, role, name, word, prefixes] = fields[..] else {
                return Err(error(
                    file,
                    line,
                    format!("a row has {} fields, not 5", fields.len()),
                ));
            };
            if !is_id(id) {
                return Err(error(
                    file,
                    line,
                    format!("the id {id:?} is not lowercase letters, digits and `-`"),
                ));
            }
            let role = match role {
                "outside" => Role::Outside,
                "data" => Role::Data,
                _ => {
                    return Err(error(
                        file,
                        line,
                        format!("the role {role:?} is not `outside` or `data`"),
                    ));
                }
            };
            let prefixes: Vec<&str> = optional(prefixes).map_or_else(Vec::new, |p| {
                p.split(' ').filter(|p| !p.is_empty()).collect()
            });
            if let Some(bad) = prefixes.iter().find(|p| !is_prefix(p)) {
                return Err(error(
                    file,
                    line,
                    format!("the prefix {bad:?} is not capitals, digits and `_`"),
                ));
            }
            catalog.targets.push(Target {
                id,
                role,
                name,
                word,
                prefixes,
            });
        }
        for (line, fields) in rows(packages) {
            let file = "packages.txt";
            let [ecosystem, package, variant, lib, target] = fields[..] else {
                return Err(error(
                    file,
                    line,
                    format!("a row has {} fields, not 5", fields.len()),
                ));
            };
            let Some(ecosystem) = Ecosystem::from_text(ecosystem) else {
                return Err(error(
                    file,
                    line,
                    format!(
                        "the ecosystem {ecosystem:?} is not `npm`, `crates`, `go`, `rubygems`, `packagist` or `pypi`"
                    ),
                ));
            };
            if package.is_empty() || package.contains(' ') {
                return Err(error(
                    file,
                    line,
                    format!("the package {package:?} is not a name"),
                ));
            }
            let row = PackageRow {
                ecosystem,
                package,
                variant: optional(variant),
                lib: optional(lib),
                target: optional(target),
            };
            catalog
                .by_package
                .entry((ecosystem, package))
                .or_default()
                .push(catalog.packages.len());
            catalog.packages.push(row);
        }
        Ok(catalog)
    }

    /// Each target, in file order.
    #[must_use]
    pub fn targets(&self) -> &[Target] {
        &self.targets
    }

    /// Each package row, in file order.
    #[must_use]
    pub fn packages(&self) -> &[PackageRow] {
        &self.packages
    }

    /// The target with this id.
    #[must_use]
    pub fn target(&self, id: &str) -> Option<&Target> {
        self.targets.iter().find(|target| target.id == id)
    }

    /// The rows whose package is the name or its start followed by `/`:
    /// the longest first. A name tries one key for each `/` in it.
    fn candidates(&self, ecosystem: Ecosystem, name: &str) -> Vec<&PackageRow> {
        let mut keys = vec![name];
        keys.extend(name.match_indices('/').map(|(at, _)| &name[..at]).rev());
        keys.into_iter()
            .filter_map(|key| self.by_package.get(&(ecosystem, key)))
            .flat_map(|indexes| indexes.iter().map(|&index| &self.packages[index]))
            .collect()
    }

    /// True when a row of the ecosystem names the package, whatever its
    /// variants: the reader keeps a fact only for such a package (21a).
    #[must_use]
    pub fn names(&self, ecosystem: Ecosystem, name: &str) -> bool {
        !self.candidates(ecosystem, name).is_empty()
    }

    /// The match of 21b (D275): the rows of the longest package that the
    /// fact reaches; each row with a variant of the fact, or else the first
    /// row with no variant. A row whose target is `None` names no engine.
    #[must_use]
    pub fn matches(
        &self,
        ecosystem: Ecosystem,
        name: &str,
        variants: &[String],
    ) -> Vec<&PackageRow> {
        let fits = |row: &&PackageRow| row.variant.is_none_or(|v| variants.iter().any(|w| w == v));
        let Some(longest) = self
            .candidates(ecosystem, name)
            .into_iter()
            .find(fits)
            .map(|row| row.package)
        else {
            return Vec::new();
        };
        let rows: Vec<&PackageRow> = self
            .candidates(ecosystem, name)
            .into_iter()
            .filter(|row| row.package == longest)
            .filter(fits)
            .collect();
        let with_variant: Vec<&PackageRow> = rows
            .iter()
            .copied()
            .filter(|row| row.variant.is_some())
            .collect();
        if with_variant.is_empty() {
            rows.into_iter().take(1).collect()
        } else {
            with_variant
        }
    }

    /// The constant or library of each row of an ecosystem that has one,
    /// with its package, in file order (`("Stripe", "stripe")`, 27c).
    #[must_use]
    pub fn libs(&self, ecosystem: Ecosystem) -> Vec<(&'static str, &'static str)> {
        self.packages
            .iter()
            .filter(|row| row.ecosystem == ecosystem)
            .filter_map(|row| row.lib.map(|lib| (lib, row.package)))
            .collect()
    }

    /// The name of the library of a crate in the code, when the catalog
    /// gives one (`async-stripe` has `stripe`).
    #[must_use]
    pub fn lib(&self, package: &str) -> Option<&'static str> {
        self.by_package
            .get(&(Ecosystem::Crates, package))
            .and_then(|indexes| indexes.iter().find_map(|&index| self.packages[index].lib))
    }
}

mod check;
mod hosts;
mod prefix;

pub use hosts::HostRow;

#[cfg(test)]
mod tests;
