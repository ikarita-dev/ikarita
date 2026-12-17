//! `exports` and `imports` of a `package.json`, and the patterns of the
//! paths of `tsconfig.json` (19c, "Exports and imports", "The paths of
//! tsconfig"): the keys with their targets, and the key that a module
//! name matches.

use ikarita_jsonc::{Node, Value};

/// The most patterns of one map, and the most targets of one pattern
/// (19a, "The limits").
pub(crate) const PATTERNS: usize = 1_000;
pub(crate) const TARGETS: usize = 100;

/// The deepest nesting of conditions that the reader follows.
const CONDITIONS: usize = 32;

/// The conditions in the order of the reader (19c); the others follow in
/// byte order.
const ORDER: [&str; 9] = [
    "source", "types", "import", "module", "browser", "worker", "node", "require", "default",
];

/// The keys of one map, each with its targets in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Map {
    pub keys: Vec<(String, Vec<String>)>,
    /// True when the file has more patterns or targets than the limits.
    pub over_limit: bool,
}

impl Map {
    /// The map of `exports`: a text, a list, an object of conditions
    /// (all for the key `.`), or an object of sub-paths.
    pub(crate) fn of_exports(node: &Node) -> Self {
        let sub_paths = node
            .members()
            .is_some_and(|members| members.iter().any(|m| m.key.starts_with('.')));
        let mut map = Map::default();
        if sub_paths {
            map.keys_of(node, |key| key.starts_with('.'));
        } else {
            let targets = map.targets(node);
            map.keys.push((".".to_owned(), targets));
        }
        map
    }

    /// The map of `imports`: an object whose keys start with `#`.
    pub(crate) fn of_imports(node: &Node) -> Self {
        let mut map = Map::default();
        map.keys_of(node, |key| key.starts_with('#'));
        map
    }

    /// The map of `paths` of a `tsconfig.json`: an object of lists.
    pub(crate) fn of_paths(node: &Node) -> Self {
        let mut map = Map::default();
        map.keys_of(node, |_| true);
        map
    }

    fn keys_of(&mut self, node: &Node, accept: fn(&str) -> bool) {
        for member in node.members().unwrap_or_default() {
            if !accept(&member.key) {
                continue;
            }
            if self.keys.len() >= PATTERNS {
                self.over_limit = true;
                break;
            }
            let targets = self.targets(&member.node);
            self.keys.push((member.key.clone(), targets));
        }
    }

    /// The targets of a value, in order, at most `TARGETS`.
    fn targets(&mut self, node: &Node) -> Vec<String> {
        let mut found = Vec::new();
        let mut stack = vec![(node, 0_usize)];
        while let Some((node, depth)) = stack.pop() {
            match &node.value {
                Value::Text(text) => found.push(text.clone()),
                Value::List(items) => stack.extend(items.iter().rev().map(|item| (item, depth))),
                Value::Table(members) if depth < CONDITIONS => {
                    let mut ordered: Vec<_> = members.iter().collect();
                    ordered.sort_by(|a, b| {
                        let rank = |key: &str| ORDER.iter().position(|o| *o == key);
                        let (x, y) = (rank(&a.key), rank(&b.key));
                        match (x, y) {
                            (Some(x), Some(y)) => x.cmp(&y),
                            (Some(_), None) => std::cmp::Ordering::Less,
                            (None, Some(_)) => std::cmp::Ordering::Greater,
                            (None, None) => a.key.cmp(&b.key),
                        }
                    });
                    stack.extend(ordered.into_iter().rev().map(|m| (&m.node, depth + 1)));
                }
                _ => {}
            }
            if found.len() > TARGETS {
                found.truncate(TARGETS);
                self.over_limit = true;
                break;
            }
        }
        found
    }

    /// The targets for a key, with the text that its `*` matched put in
    /// place of each `*`: an exact key wins, else the key with one `*` and
    /// the longest text before it. `None` when no key matches.
    pub(crate) fn find(&self, request: &str) -> Option<Vec<String>> {
        if let Some((_, targets)) = self.keys.iter().find(|(key, _)| key == request) {
            return Some(targets.clone());
        }
        let (targets, matched) = self
            .keys
            .iter()
            .filter_map(|(key, targets)| {
                let (before, after) = key.split_once('*')?;
                if after.contains('*') || request.len() < before.len() + after.len() {
                    return None;
                }
                let middle = request.strip_prefix(before)?.strip_suffix(after)?;
                Some((before.len(), targets, middle))
            })
            .max_by_key(|(length, _, _)| *length)
            .map(|(_, targets, middle)| (targets, middle))?;
        Some(
            targets
                .iter()
                .map(|target| target.replace('*', matched))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests;
