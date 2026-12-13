//! The candidates (04a, step 1 of "How the reader finds its files"): each
//! `Cargo.toml` outside a skipped path and outside a folder `tests`,
//! `examples` or `benches`, sorted by the number of `/`, then in byte
//! order.

/// The skipped folders of all readers (03a), without the names that start
/// with `.`.
const SKIPPED: [&str; 4] = ["testdata", "node_modules", "target", "vendor"];

/// The folders that the Rust reader also skips for its candidates (04a).
pub(crate) const NOT_PARTS: [&str; 3] = ["tests", "examples", "benches"];

/// The candidates of the list of files, in the order of step 3.
pub(crate) fn candidates(files: &[String]) -> Vec<String> {
    let mut found: Vec<String> = files
        .iter()
        .filter(|path| is_candidate(path))
        .cloned()
        .collect();
    found.sort_by(|a, b| depth(a).cmp(&depth(b)).then_with(|| a.cmp(b)));
    found
}

fn is_candidate(path: &str) -> bool {
    let mut names: Vec<&str> = path.split('/').collect();
    let file = names.pop();
    file == Some("Cargo.toml")
        && names.iter().all(|name| {
            !name.starts_with('.') && !SKIPPED.contains(name) && !NOT_PARTS.contains(name)
        })
}

fn depth(path: &str) -> usize {
    path.matches('/').count()
}

#[cfg(test)]
mod tests;
