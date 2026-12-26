//! The content of each part (07a, "The content of a part"): the hash of
//! each of its files and of its span. Each file is read one time; the
//! work grows with the lines and the spans of a file, not with their
//! square.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{PartFact, StableName};

use crate::error::CoreError;
use crate::hash::{LineRange, Lines, file_hash, file_hash_streamed, merge_ranges, span_hash};
use crate::source::FileBytes;

/// The hashes of the content of one part (07a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartContent {
    pub part: StableName,
    /// One item for each path of `files` of the part, in the same order.
    pub files: Vec<FileHash>,
    /// The hash of the span, or `None` when the part has no span.
    pub span: Option<String>,
}

/// The hash of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileHash {
    pub path: String,
    /// The SHA-256 of its bytes, or the text of `FileBytes::known`.
    pub sha256: String,
}

/// A module written inside a file: its name, its parent and its lines.
struct Inline<'a> {
    name: &'a StableName,
    parent: Option<&'a StableName>,
    range: LineRange,
}

/// The content of each part, sorted by part.
pub(crate) fn contents(
    parts: &[&PartFact],
    owned: &BTreeMap<StableName, Vec<String>>,
    files: &dyn FileBytes,
) -> Result<Vec<PartContent>, CoreError> {
    let mut inline: HashMap<&str, Vec<Inline>> = HashMap::new();
    for part in parts {
        if let Some(span) = &part.span {
            inline.entry(span.path.as_str()).or_default().push(Inline {
                name: &part.name,
                parent: part.parent.as_ref(),
                range: (span.first_line, span.last_line),
            });
        }
    }
    let paths: BTreeSet<&str> = owned
        .values()
        .flatten()
        .map(String::as_str)
        .chain(inline.keys().copied())
        .collect();
    let owned_paths: BTreeSet<&str> = owned.values().flatten().map(String::as_str).collect();
    let mut file_hashes: HashMap<String, String> = HashMap::new();
    let mut span_hashes: HashMap<&StableName, String> = HashMap::new();
    // A file with no module written inside it (each file that is not code,
    // and most code) is hashed as a stream.
    let (mut streamed, with_modules): (Vec<&str>, Vec<&str>) = paths
        .into_iter()
        .partition(|path| !inline.contains_key(path));
    file_hashes.extend(files.known(&streamed)?);
    streamed.retain(|path| !file_hashes.contains_key(*path));
    files.each(&streamed, &mut |path, reader| {
        file_hashes.insert(path.to_owned(), file_hash_streamed(reader)?);
        Ok(())
    })?;
    for path in with_modules {
        let read_failed = |error: std::io::Error| CoreError::ReadFailed {
            path: path.to_owned(),
            message: error.to_string(),
        };
        let modules = inline.get(path).map_or(&[][..], Vec::as_slice);
        let bytes = files.bytes(path).map_err(read_failed)?;
        if owned_paths.contains(path) {
            let spans = modules.iter().map(|module| module.range).collect();
            file_hashes.insert(path.to_owned(), file_hash(&bytes, spans));
        }
        let lines = Lines::new(&bytes);
        for (module, inner) in modules.iter().zip(inner_ranges(modules)) {
            span_hashes.insert(module.name, span_hash(&lines, module.range, &inner));
        }
    }
    let mut sorted: Vec<&PartFact> = parts.to_vec();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(sorted
        .into_iter()
        .map(|part| PartContent {
            part: part.name.clone(),
            files: owned
                .get(&part.name)
                .into_iter()
                .flatten()
                .map(|path| FileHash {
                    path: path.clone(),
                    sha256: file_hashes.get(path.as_str()).cloned().unwrap_or_default(),
                })
                .collect(),
            span: span_hashes.remove(&part.name),
        })
        .collect())
}

/// For each module written inside one file, in the same order: the merged spans of its
/// descendants in that file (the modules whose parent chain reaches it
/// through modules of the same file). Computed from the leaves up, each
/// module one time; a module in a cycle of parents gets no inner range.
fn inner_ranges(modules: &[Inline]) -> Vec<Vec<LineRange>> {
    let index: HashMap<&StableName, usize> = modules
        .iter()
        .enumerate()
        .map(|(at, module)| (module.name, at))
        .collect();
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); modules.len()];
    let mut roots = Vec::new();
    for (at, module) in modules.iter().enumerate() {
        match module.parent.and_then(|parent| index.get(parent)) {
            Some(&parent) => children[parent].push(at),
            None => roots.push(at),
        }
    }
    // The order of a walk from the roots: each parent before its children.
    let mut order = Vec::with_capacity(modules.len());
    let mut stack = roots;
    while let Some(at) = stack.pop() {
        order.push(at);
        stack.extend(&children[at]);
    }
    // `covered[m]`: the span of m and of each of its descendants.
    let mut covered: Vec<Vec<LineRange>> = vec![Vec::new(); modules.len()];
    let mut inner: Vec<Vec<LineRange>> = vec![Vec::new(); modules.len()];
    for &at in order.iter().rev() {
        let below: Vec<LineRange> = children[at]
            .iter()
            .flat_map(|child| covered[*child].iter().copied())
            .collect();
        inner[at] = merge_ranges(below);
        let mut own = inner[at].clone();
        own.push(modules[at].range);
        covered[at] = merge_ranges(own);
    }
    inner
}

#[cfg(test)]
mod tests;
