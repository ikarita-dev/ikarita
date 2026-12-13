//! The removal of the root of the tree from a text (03a, 03e): each
//! occurrence of the root followed by `/`, and of the root after its
//! symbolic links are resolved.

use std::path::{Path, PathBuf};

/// The texts to remove, the longest first: when one root is the end of the
/// other (`/var/…` and `/private/var/…` on macOS), the longer one goes as
/// a whole.
#[derive(Clone, Debug)]
pub struct RootText {
    prefixes: Vec<Vec<u8>>,
}

impl RootText {
    pub fn new(root: &Path, resolved: Option<&Path>) -> Self {
        let mut prefixes: Vec<Vec<u8>> =
            std::iter::once(root).chain(resolved).map(prefix).collect();
        prefixes.sort_by(|left, right| right.len().cmp(&left.len()).then(left.cmp(right)));
        prefixes.dedup();
        RootText { prefixes }
    }

    /// The bytes without each occurrence of a prefix.
    pub fn remove(&self, bytes: &[u8]) -> Vec<u8> {
        let mut kept = Vec::with_capacity(bytes.len());
        let mut rest = bytes;
        while let Some(&first) = rest.first() {
            match self.prefixes.iter().find(|prefix| rest.starts_with(prefix)) {
                Some(prefix) => rest = &rest[prefix.len()..],
                None => {
                    kept.push(first);
                    rest = &rest[1..];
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
