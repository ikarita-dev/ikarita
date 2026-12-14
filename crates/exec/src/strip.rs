//! The removal of the root of the tree from a text (03a, 03e): each
//! occurrence of the root followed by `/`, and of the root after its
//! symbolic links are resolved; and the same roots without their first
//! `/` at the start of a path, as `cargo` prints a path from its folder
//! `/` (` --> tmp/x/Cargo.toml:1:9`).

use std::path::{Path, PathBuf};

/// The texts to remove, the longest first: when one root is the end of the
/// other (`/var/…` and `/private/var/…` on macOS), the longer one goes as
/// a whole. `relative` are the same roots without their first `/`.
#[derive(Clone, Debug)]
pub struct RootText {
    prefixes: Vec<Vec<u8>>,
    relative: Vec<Vec<u8>>,
}

impl RootText {
    pub fn new(root: &Path, resolved: Option<&Path>) -> Self {
        let mut prefixes: Vec<Vec<u8>> =
            std::iter::once(root).chain(resolved).map(prefix).collect();
        prefixes.sort_by(|left, right| right.len().cmp(&left.len()).then(left.cmp(right)));
        prefixes.dedup();
        // The root `/` has no form without its first `/`.
        let relative = prefixes
            .iter()
            .filter_map(|prefix| prefix.strip_prefix(b"/"))
            .filter(|rest| *rest != b"/")
            .map(<[u8]>::to_vec)
            .collect();
        RootText { prefixes, relative }
    }

    /// The bytes without each occurrence of a prefix, and without each
    /// prefix without its first `/` at the start of a path: at the start
    /// of the bytes, or after a space, a line end, a quote, a backquote,
    /// `(`, `[`, `<` or `=`.
    pub fn remove(&self, bytes: &[u8]) -> Vec<u8> {
        let mut kept = Vec::with_capacity(bytes.len());
        let mut rest = bytes;
        let mut start = true;
        while let Some(&first) = rest.first() {
            let found = self
                .prefixes
                .iter()
                .find(|prefix| rest.starts_with(prefix))
                .or_else(|| {
                    start
                        .then(|| self.relative.iter().find(|prefix| rest.starts_with(prefix)))
                        .flatten()
                });
            match found {
                Some(prefix) => {
                    rest = &rest[prefix.len()..];
                    start = false;
                }
                None => {
                    kept.push(first);
                    rest = &rest[1..];
                    start = starts_a_path(first);
                }
            }
        }
        kept
    }

    /// The text without each occurrence of a prefix.
    pub fn remove_from_text(&self, text: &str) -> String {
        String::from_utf8_lossy(&self.remove(text.as_bytes())).into_owned()
    }
}

/// True when a path can start after the byte.
fn starts_a_path(byte: u8) -> bool {
    byte.is_ascii_whitespace() || b"'\"`([<=".contains(&byte)
}

/// The root followed by `/`. A `/` at the end of the root is not doubled.
fn prefix(root: &Path) -> Vec<u8> {
    let normal: PathBuf = root.components().collect();
    let mut bytes = path_bytes(&normal);
    bytes.push(b'/');
    bytes
}

#[cfg(unix)]
fn path_bytes(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}

#[cfg(not(unix))]
fn path_bytes(path: &Path) -> Vec<u8> {
    path.to_string_lossy().into_owned().into_bytes()
}

#[cfg(test)]
mod tests;
