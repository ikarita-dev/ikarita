//! The hosts of the catalog (22b, D303): `hosts.txt` maps the host of an
//! address to the same targets as the packages, so that a package and an
//! address of one service give one box. A `*` matches exactly one label.

use super::{Catalog, CatalogError, is_id, rows};

/// One row of `hosts.txt`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostRow {
    /// Lowercase labels separated by `.`; a label can be `*`.
    pub host: &'static str,
    /// The id of the target, or `None` for a host that is never a service
    /// (`-`).
    pub target: Option<&'static str>,
}

/// True for a label of letters, digits and `-` in lowercase, or `*`.
fn is_label(label: &str) -> bool {
    label == "*"
        || (!label.is_empty()
            && label
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
}

/// True for a host of the form of 22b: labels, at least two that are not
/// `*`, and a last label that is not `*`.
fn is_host(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    labels.iter().all(|label| is_label(label))
        && labels.iter().filter(|label| **label != "*").count() >= 2
        && labels.last() != Some(&"*")
}

/// The rows of `hosts.txt`.
pub(super) fn parse(text: &'static str) -> Result<Vec<HostRow>, CatalogError> {
    let file = "hosts.txt";
    let mut list = Vec::new();
    for (line, fields) in rows(text) {
        let [host, target] = fields[..] else {
            return Err(CatalogError {
                file,
                line,
                message: format!("a row has {} fields, not 2", fields.len()),
            });
        };
        if !is_host(host) {
            return Err(CatalogError {
                file,
                line,
                message: format!(
                    "the host {host:?} is not lowercase labels with at most a `*` for a label"
                ),
            });
        }
        if target != "-" && !is_id(target) {
            return Err(CatalogError {
                file,
                line,
                message: format!("the target {target:?} is not an id or `-`"),
            });
        }
        list.push(HostRow {
            host,
            target: (target != "-").then_some(target),
        });
    }
    Ok(list)
}

impl Catalog {
    /// Each host row, in file order.
    #[must_use]
    pub fn hosts(&self) -> &[HostRow] {
        &self.hosts
    }

    /// The match of 22b: the row whose labels are equal to the labels of
    /// the host, or `*`, with the most labels that are not `*`; among
    /// those, the first in the file. The host is already in lowercase.
    #[must_use]
    pub fn host(&self, host: &str) -> Option<&HostRow> {
        let labels: Vec<&str> = host.split('.').collect();
        let mut best: Option<(usize, &HostRow)> = None;
        for row in &self.hosts {
            let pattern: Vec<&str> = row.host.split('.').collect();
            let fits = pattern.len() == labels.len()
                && pattern
                    .iter()
                    .zip(&labels)
                    .all(|(want, have)| *want == "*" || want == have);
            if !fits {
                continue;
            }
            let rank = pattern.iter().filter(|label| **label != "*").count();
            if best.is_none_or(|(old, _)| rank > old) {
                best = Some((rank, row));
            }
        }
        best.map(|(_, row)| row)
    }
}

#[cfg(test)]
mod tests;
