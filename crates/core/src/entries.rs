//! The entries of the description files in the map (29a, D513 to D517): puts the text of each entry before the texts of the code, computes the hash of the code of a part, and names the file of each part.

use std::collections::BTreeMap;
use std::io;

use ikarita_model::{Description, EntryText, Map, Part, Role, StableName};

use crate::build::CoreMap;
use crate::describe::{code_description, uniform_text};
use crate::error::CoreError;
use crate::hash::{Lines, lfs_oid, sha256_hex};
use crate::pages::page_paths;
use crate::sentence::first_sentence;
use crate::source::FileBytes;

/// The most bytes of the text of an entry.
pub const MOST_BYTES: usize = 2_000;

/// The folder of the description files, from the folder of the map.
pub const DESCRIPTIONS: &str = "descriptions";

/// The file of the parts with no App, from the folder of the map.
const TOP: &str = "descriptions/top.toml";

/// The hexadecimal digits of the hash of the code.
const DIGITS: usize = 16;

/// One entry of a description file: the text of one part. An entry that a
/// person wrote by hand can have only a text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub text: String,
    pub by: Option<String>,
    /// RFC 3339, as written.
    pub at: Option<String>,
    /// The full hash of the commit under the text (29a, `commit`).
    pub commit: Option<String>,
    /// The hash of the code of the part when the text was written.
    pub code: Option<String>,
}

/// The text of an entry in its uniform form (29a, "The entry"), or the
/// first rule that it breaks, as one sentence for a person.
///
/// # Errors
///
/// The sentence of the rule.
pub fn entry_text(text: &str) -> Result<String, &'static str> {
    const NO_SENTENCE: &str = "Write at least one sentence.";
    let text = uniform_text(text).ok_or(NO_SENTENCE)?;
    if text
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err("Remove the control characters.");
    }
    if text.len() > MOST_BYTES {
        return Err("Use at most 2 000 bytes.");
    }
    first_sentence(&text).ok_or(NO_SENTENCE)?;
    Ok(text)
}

/// Puts the entries, by stable name, into the map: each part with an entry
/// gets its text first, and the summary of the entry; each other part gets
/// the description of its code. A second call replaces the first one. An
/// entry of no part changes nothing.
///
/// # Errors
///
/// `ReadFailed` for a file of a part with an entry that cannot be read;
/// `Internal` for map data that breaks a rule of the model.
pub fn put_entries(
    core: &mut CoreMap,
    entries: &BTreeMap<&str, &Entry>,
    files: &dyn FileBytes,
) -> Result<(), CoreError> {
    let mut inside: BTreeMap<&StableName, Vec<&StableName>> = BTreeMap::new();
    for part in &core.map.parts {
        if let Some(parent) = &part.parent {
            inside.entry(parent).or_default().push(&part.name);
        }
    }
    let mut made = Vec::with_capacity(core.map.parts.len());
    for part in &core.map.parts {
        let (doc, manifest) = part.description.as_ref().map_or((None, None), |old| {
            (old.doc_comment.clone(), old.manifest_description.clone())
        });
        let of_code = code_description(doc, manifest);
        let Some(entry) = entries.get(part.name.as_str()) else {
            made.push(of_code);
            continue;
        };
        let code_changed = match &entry.code {
            Some(code) => {
                let inside = inside.get(&part.name).map_or(&[][..], Vec::as_slice);
                *code != hash_of(part, inside, files)?
            }
            None => false,
        };
        let Some(summary) = first_sentence(&entry.text) else {
            made.push(of_code);
            continue;
        };
        let (doc_comment, manifest_description) = of_code.map_or((None, None), |code| {
            (code.doc_comment, code.manifest_description)
        });
        made.push(Some(Description {
            summary,
            description_file: Some(EntryText {
                text: entry.text.clone(),
                by: entry.by.clone(),
                at: entry.at.clone(),
                commit: entry.commit.clone(),
                code_changed,
            }),
            doc_comment,
            manifest_description,
        }));
    }
    for (part, description) in core.map.parts.iter_mut().zip(made) {
        part.description = description;
    }
    core.map.check().map_err(|problem| CoreError::Internal {
        message: format!("the map data breaks a rule of the model: {problem}"),
    })
}

/// The hash of the code of a part (29a, "The hash of the code"; D515,
/// D549): `sha256:` and 16 hexadecimal digits of the hash of a list of
/// lines: its files, the lines of its span, the parts directly inside it
/// and its facts.
///
/// # Errors
///
/// `ReadFailed` for a file that cannot be read.
pub fn code_hash(map: &Map, part: &Part, files: &dyn FileBytes) -> Result<String, CoreError> {
    let inside: Vec<&StableName> = map
        .parts
        .iter()
        .filter(|item| item.parent.as_ref() == Some(&part.name))
        .map(|item| &item.name)
        .collect();
    hash_of(part, &inside, files)
}

/// The hash of the code of a part with the parts directly `inside` it, in
/// the order of their stable names.
fn hash_of(
    part: &Part,
    inside: &[&StableName],
    files: &dyn FileBytes,
) -> Result<String, CoreError> {
    let bytes = |path: &str| {
        files
            .bytes(path)
            .map_err(|error: io::Error| CoreError::ReadFailed {
                path: path.to_owned(),
                message: error.to_string(),
            })
    };
    // The bytes count, not their place: a file that only moves, or a
    // module that only goes down in its file, is the same code (D549).
    let mut hashes = Vec::with_capacity(part.files.len());
    for path in &part.files {
        hashes.push(content_hash(&bytes(path)?));
    }
    hashes.sort();
    let mut list: String = hashes.iter().map(|hash| format!("file {hash}\n")).collect();
    if let Some(span) = &part.span {
        let text = unix(&bytes(&span.path)?);
        let lines = Lines::new(&text);
        let hash = lines.hash_except((span.first_line, span.last_line), &[]);
        list.push_str(&format!("lines {hash}\n"));
    }
    for name in inside {
        list.push_str(&format!("part {name}\n"));
    }
    for fact in &part.facts {
        list.push_str(&format!("fact {} {}\n", fact.name, fact.value));
    }
    Ok(format!("sha256:{}", &sha256_hex(list.as_bytes())[..DIGITS]))
}

/// The revision of the bytes of a description file (29c, "Save"): the
/// same short form as the hash of the code.
#[must_use]
pub fn revision(bytes: &[u8]) -> String {
    format!("sha256:{}", &sha256_hex(bytes)[..DIGITS])
}

/// The hash of a file, the same in each clone: the oid of a Git LFS
/// pointer, the bytes of a file with a NUL byte as they are, else the
/// bytes with each CR LF and each CR as LF (git takes a file with a NUL
/// byte for a binary file too, and never changes its line ends).
fn content_hash(bytes: &[u8]) -> String {
    if let Some(oid) = lfs_oid(bytes) {
        return oid.to_owned();
    }
    sha256_hex(&unix(bytes))
}

/// The bytes with LF line ends, or a binary file as it is.
fn unix(bytes: &[u8]) -> Vec<u8> {
    if !bytes.contains(&b'\r') || bytes.contains(&0) {
        return bytes.to_vec();
    }
    let mut out = Vec::with_capacity(bytes.len());
    for (at, &byte) in bytes.iter().enumerate() {
        match byte {
            b'\r' if bytes.get(at + 1) == Some(&b'\n') => {}
            b'\r' => out.push(b'\n'),
            _ => out.push(byte),
        }
    }
    out
}

/// The description file of each part (29a, "Where"), from the folder of
/// the map, by part, with the App that holds the part: the file of the App
/// of its parent chain, or `None` and the file of the parts with no App.
#[must_use]
pub fn entry_files(map: &Map) -> BTreeMap<StableName, (Option<StableName>, String)> {
    let pages: BTreeMap<StableName, String> = page_paths(map).into_iter().collect();
    let parts: BTreeMap<&StableName, &Part> =
        map.parts.iter().map(|part| (&part.name, part)).collect();
    map.parts
        .iter()
        .map(|part| {
            let mut top = part;
            for _ in 0..map.parts.len() {
                match top.parent.as_ref().and_then(|up| parts.get(up)) {
                    Some(up) => top = up,
                    None => break,
                }
            }
            let of_app = (top.role == Role::App)
                .then(|| pages.get(&top.name)?.strip_suffix(".md"))
                .flatten();
            let file = match of_app {
                Some(page) => (
                    Some(top.name.clone()),
                    format!("{DESCRIPTIONS}/{page}.toml"),
                ),
                None => (None, TOP.to_owned()),
            };
            (part.name.clone(), file)
        })
        .collect()
}

#[cfg(test)]
mod tests;
