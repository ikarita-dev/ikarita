//! The entries of the description files in the map (29a, D513 to D517): puts the text of each entry before the texts of the code, computes the hash of the code of a part, and names the file of each part.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use ikarita_model::{
    Comments, DATA_LIMIT, Description, EntryText, Map, Part, Role, StableName, unix_bytes,
};

use crate::build::CoreMap;
use crate::code_text::{CommentReader, code_text};
use crate::describe::{code_description, uniform_text};
use crate::error::CoreError;
use crate::hash::{Lines, file_hash_streamed, lfs_oid, sha256_hex};
use crate::pages::page_paths;
use crate::pages::text::one_line;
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

impl Entry {
    /// The entry as the map has it.
    fn shown(&self, code_changed: bool) -> EntryText {
        EntryText {
            text: self.text.clone(),
            by: self.by.clone(),
            at: self.at.clone(),
            commit: self.commit.clone(),
            code_changed,
        }
    }
}

/// True when a page of the committed map shows the entry as the text of
/// the code of its part: it has the quiet line of the entry, and not the
/// line that says that the code changed (29a, "An update of the tool").
#[must_use]
pub fn says_current(page: &str, entry: &Entry) -> bool {
    let has = |code_changed: bool| {
        entry
            .shown(code_changed)
            .written()
            .map(|line| page.lines().any(|at| at == one_line(&line)))
    };
    has(false).unwrap_or(true) && has(true) != Some(true)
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
    comments: &dyn CommentReader,
) -> Result<(), CoreError> {
    let described = core.map.parts.iter().filter(|part| {
        entries
            .get(part.name.as_str())
            .is_some_and(|entry| entry.code.is_some())
    });
    let code = Code::read(described, files, comments)?;
    let inside = parts_inside(&core.map);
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
            Some(hash) => {
                let inside = inside.get(&part.name).map_or(&[][..], Vec::as_slice);
                *hash != hash_of(part, inside, &code)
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
            description_file: Some(entry.shown(code_changed)),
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

/// The hash of the code of each of the parts, in their order (29a, "The
/// hash of the code"; D515, D549, D595): `sha256:` and 16 hexadecimal
/// digits of the hash of a list of lines: the files of the part, the lines
/// of its span, the parts directly inside it and its facts.
///
/// # Errors
///
/// `ReadFailed` for a file that cannot be read.
pub fn code_hashes(
    map: &Map,
    parts: &[&Part],
    files: &dyn FileBytes,
    comments: &dyn CommentReader,
) -> Result<Vec<String>, CoreError> {
    let inside = parts_inside(map);
    let code = Code::read(parts.iter().copied(), files, comments)?;
    Ok(parts
        .iter()
        .map(|part| {
            let inside = inside.get(&part.name).map_or(&[][..], Vec::as_slice);
            hash_of(part, inside, &code)
        })
        .collect())
}

/// The parts directly inside each part, in the order of their names.
fn parts_inside(map: &Map) -> BTreeMap<&StableName, Vec<&StableName>> {
    let mut inside: BTreeMap<&StableName, Vec<&StableName>> = BTreeMap::new();
    for part in &map.parts {
        if let Some(parent) = &part.parent {
            inside.entry(parent).or_default().push(&part.name);
        }
    }
    inside
}

/// The files of some parts, with their comments.
pub(crate) struct Code(BTreeMap<String, Content>);

/// The content of a file for its hash.
enum Content {
    Bytes(Vec<u8>, Option<Comments>),
    /// The hash of a file that is too large to keep, as it is.
    Large(String),
}

impl Code {
    fn read<'m>(
        parts: impl Iterator<Item = &'m Part>,
        files: &dyn FileBytes,
        comments: &dyn CommentReader,
    ) -> Result<Code, CoreError> {
        let paths: BTreeSet<&String> = parts
            .flat_map(|part| part.files.iter().chain(part.span.as_ref().map(|s| &s.path)))
            .collect();
        Code::of(paths.into_iter().cloned().collect(), files, comments)
    }

    /// The files with these paths.
    pub(crate) fn of(
        paths: Vec<String>,
        files: &dyn FileBytes,
        comments: &dyn CommentReader,
    ) -> Result<Code, CoreError> {
        let mut found: BTreeMap<&str, Option<Comments>> = paths
            .iter()
            .map(String::as_str)
            .zip(comments.comments(&paths))
            .collect();
        let names: Vec<&str> = found.keys().copied().collect();
        let mut all = BTreeMap::new();
        files.each(&names, &mut |path, reader| {
            let mut bytes = Vec::new();
            reader.take(DATA_LIMIT + 1).read_to_end(&mut bytes)?;
            let comments = found.remove(path).flatten();
            let content = if bytes.len() as u64 > DATA_LIMIT {
                Content::Large(file_hash_streamed(bytes.as_slice().chain(reader))?)
            } else {
                Content::Bytes(bytes, comments)
            };
            all.insert(path.to_owned(), content);
            Ok(())
        })?;
        Ok(Code(all))
    }

    /// The line of a file, or of some of its lines: `code` and the hash of
    /// its code when its reader found the comments, else `word` and the
    /// hash of its bytes.
    pub(crate) fn line(&self, word: &str, path: &str, lines: Option<(u32, u32)>) -> String {
        let (bytes, comments) = match self.0.get(path) {
            None => return format!("{word} none\n"),
            Some(Content::Large(hash)) => return format!("{word} {hash}\n"),
            Some(Content::Bytes(bytes, comments)) => (bytes, comments),
        };
        let unix = unix_bytes(bytes);
        let range = lines.map_or(0..unix.len(), |lines| Lines::new(&unix).range(lines));
        let code = comments.as_ref().and_then(|comments| {
            let text = std::str::from_utf8(&unix).ok()?;
            code_text(text, range.clone(), comments)
        });
        match code {
            Some(code) => format!("code {}\n", sha256_hex(code.as_bytes())),
            None => match lfs_oid(bytes) {
                Some(oid) => format!("{word} {oid}\n"),
                None => format!("{word} {}\n", sha256_hex(&unix[range])),
            },
        }
    }
}

/// The hash of the code of a part with the parts directly `inside` it, in
/// the order of their stable names.
fn hash_of(part: &Part, inside: &[&StableName], code: &Code) -> String {
    // The bytes count, not their place: a file that only moves, or a
    // module that only goes down in its file, is the same code (D549).
    let mut lines: Vec<String> = part
        .files
        .iter()
        .map(|path| code.line("file", path, None))
        .collect();
    lines.sort();
    let mut list = lines.concat();
    if let Some(span) = &part.span {
        let lines = (span.first_line, span.last_line);
        list.push_str(&code.line("lines", &span.path, Some(lines)));
    }
    for name in inside {
        list.push_str(&format!("part {name}\n"));
    }
    for fact in &part.facts {
        list.push_str(&format!("fact {} {}\n", fact.name, fact.value));
    }
    format!("sha256:{}", &sha256_hex(list.as_bytes())[..DIGITS])
}

/// The revision of the bytes of a description file (29c, "Save"): the
/// same short form as the hash of the code.
#[must_use]
pub fn revision(bytes: &[u8]) -> String {
    format!("sha256:{}", &sha256_hex(bytes)[..DIGITS])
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
