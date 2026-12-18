//! The path of the page of each part (09a, "The file of each part", D150):
//! the encoding `E` of a name, the encoding `F` of a folder, the path of
//! each role, and the two rules of each segment.

use std::collections::HashMap;
use std::fmt::Write as _;

use ikarita_model::{Part, Role, StableName};

use crate::hash::sha256_hex;

/// A segment longer than this is cut (09a, "Long names").
const LONG_SEGMENT: usize = 100;
/// The bytes that a long segment keeps before `~~`.
const LONG_KEEP: usize = 80;
/// The hexadecimal digits of the SHA-256 after `~~`.
const LONG_HASH: usize = 16;
/// The names that a segment must not be (09a, "Reserved names"): names
/// that Windows refuses, and `index` and `log`, whose `.md` files OKF
/// reserves at each level of a bundle.
const RESERVED: [&str; 6] = ["con", "prn", "aux", "nul", "index", "log"];

/// `E` of 09a: one piece of text as a piece of a path.
pub(crate) fn encode(text: &str) -> String {
    encode_with(text, false)
}

/// `F` of 09a: the path of a folder as a piece of a path.
pub(crate) fn encode_folder(folder: &str) -> String {
    if folder == "." {
        return "@root".to_owned();
    }
    encode_with(folder, true)
}

/// `E`, or `F` when `folder` is true: then `/` is `-`, and each `-` and
/// each `.` is escaped.
fn encode_with(text: &str, folder: bool) -> String {
    let bytes = text.as_bytes();
    let last = bytes.len().saturating_sub(1);
    let mut out = String::with_capacity(bytes.len());
    let mut upper = false;
    for (at, &byte) in bytes.iter().enumerate() {
        let inner = at != 0 && at != last;
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' => {
                if byte.is_ascii_uppercase() != upper {
                    out.push('+');
                    upper = !upper;
                }
                out.push(char::from(byte.to_ascii_lowercase()));
            }
            b'0'..=b'9' | b'_' => out.push(char::from(byte)),
            b'/' if folder => out.push('-'),
            b'-' if !folder && inner && bytes[at - 1] != b'-' => out.push('-'),
            b'.' if !folder && inner => out.push('.'),
            _ => escape_byte(byte, &mut out),
        }
    }
    out
}

/// `~` and the two lowercase hexadecimal digits of the byte.
fn escape_byte(byte: u8, out: &mut String) {
    // Writing to a String cannot fail.
    let _ = write!(out, "~{byte:02x}");
}

/// The two rules of each segment (09a): a reserved name, a long name.
fn segment(text: String) -> String {
    let reserved = RESERVED.contains(&text.as_str())
        || (text.len() == 4
            && (text.starts_with("com") || text.starts_with("lpt"))
            && text.as_bytes()[3].is_ascii_digit());
    if reserved {
        let mut out = String::new();
        escape_byte(text.as_bytes()[0], &mut out);
        out.push_str(&text[1..]);
        return out;
    }
    if text.len() <= LONG_SEGMENT {
        return text;
    }
    // Each byte of a segment is ASCII, so each cut is on a character.
    let mut keep = LONG_KEEP;
    let bytes = text.as_bytes();
    if bytes[keep - 1] == b'~' {
        keep -= 1;
    } else if bytes[keep - 2] == b'~' {
        keep -= 2;
    }
    let hash = sha256_hex(text.as_bytes());
    format!("{}~~{}", &text[..keep], &hash[..LONG_HASH])
}

/// The segments of the folder of the page of each part (the path of the
/// page without `.md`), by part. A part whose parent is not in the map
/// (never the case in a map of the core) is placed as if it had no
/// parent.
pub(crate) struct PagePaths<'a> {
    folders: HashMap<&'a StableName, Vec<String>>,
}

impl<'a> PagePaths<'a> {
    /// The paths of the pages of each part of the map.
    pub(crate) fn new(parts: &HashMap<&'a StableName, &'a Part>) -> Self {
        let mut paths = PagePaths {
            folders: HashMap::with_capacity(parts.len()),
        };
        let mut names: Vec<&&StableName> = parts.keys().collect();
        names.sort();
        for &name in names {
            // The chain of parents with no path yet, from the part up.
            let mut chain = vec![parts[name]];
            while let Some(parent) = chain
                .last()
                .and_then(|part| part.parent.as_ref())
                .and_then(|parent| parts.get(parent))
            {
                if paths.folders.contains_key(&parent.name) || chain.len() > parts.len() {
                    break;
                }
                chain.push(parent);
            }
            for part in chain.into_iter().rev() {
                let parent = part
                    .parent
                    .as_ref()
                    .and_then(|parent| paths.folders.get(parent));
                let folder = own_segments(part, parent.map(Vec::as_slice));
                paths.folders.insert(&part.name, folder);
            }
        }
        paths
    }

    /// The path of the page of the part, from the folder of the map.
    pub(crate) fn page(&self, name: &StableName) -> String {
        let mut path = self.folder(name).join("/");
        path.push_str(".md");
        path
    }

    /// The segments of the folder of the page of the part.
    pub(crate) fn folder(&self, name: &StableName) -> &[String] {
        self.folders.get(name).map_or(&[], Vec::as_slice)
    }
}

/// The segments of the folder of the page of one part, from the segments
/// of the folder of the page of its parent (09a, "The path of each role").
fn own_segments(part: &Part, parent: Option<&[String]>) -> Vec<String> {
    let own = match part.role {
        Role::App => vec![part.kind.to_string(), app_piece(&part.name)],
        Role::Inside => inside_pieces(part),
        Role::Data => vec!["data-store".to_owned(), fact_piece(part)],
        Role::Outside => vec!["outside-service".to_owned(), fact_piece(part)],
        Role::Job => vec!["job".to_owned(), fact_piece(part)],
    };
    // The segments of the parent already had the two rules.
    let mut pieces: Vec<String> = match (part.role, parent) {
        (Role::Inside, Some(parent)) => parent.to_vec(),
        _ => Vec::new(),
    };
    pieces.extend(own.into_iter().map(segment));
    pieces
}

/// The segment of an app: `F` of the path in its stable name; for a crate,
/// `E` of the package name, with `@` and `F` of its folder when the name
/// has one.
fn app_piece(name: &StableName) -> String {
    let key = name.key();
    if name.key_is_path() {
        return encode_folder(key);
    }
    match key.split_once('@') {
        Some((package, folder)) => format!("{}@{}", encode(package), encode_folder(folder)),
        None => encode(key),
    }
}

/// The segments of a part inside an app, below its parent: its label, and
/// before it the target of a module of a later target. A part whose key
/// is a path below a parent whose key is not a path (the binary of a
/// crate, D366, D369) is kind `-` E(label): a module name has no `-`, so
/// it never meets the page of a module.
fn inside_pieces(part: &Part) -> Vec<String> {
    if part.name.key_is_path() {
        let parent_is_path = part.parent.as_ref().is_none_or(StableName::key_is_path);
        if !parent_is_path {
            return vec![format!("{}-{}", part.kind, encode(&part.label))];
        }
        return vec![encode_folder(&part.label)];
    }
    let target = later_target(part).map(|target| format!("@{}", encode(target)));
    target.into_iter().chain([encode(&part.label)]).collect()
}

/// The target of a top module of a later target: the text between `~`
/// and the next `::`, after the key of the parent.
fn later_target(part: &Part) -> Option<&str> {
    let key = part.parent.as_ref()?.key();
    let rest = part.name.key().strip_prefix(key)?;
    let rest = rest.strip_prefix('~')?;
    rest.split_once("::").map(|(target, _)| target)
}

/// The segment of a part that is not code: for a service and a database,
/// the kind, `-` and `E(key)`; else the kind, `-` and `E(label)`,
/// with `@` and `F(qualifier)` when the stable name has a qualifier; or
/// the kind, `-@` and `F` of the key, when the key does not start with the
/// label.
fn fact_piece(part: &Part) -> String {
    let (kind, key) = (&part.kind, part.name.key());
    // A service and a database: the id of the catalog, not the label,
    // which has capitals and spaces (21d, "The pages"); a web address: its
    // site, not the label, which can change (22d).
    if crate::services::KINDS.contains(&kind.as_str()) || kind.as_str() == crate::addresses::KIND {
        return format!("{kind}-{}", encode(key));
    }
    let piece = format!("{kind}-{}", encode(&part.label));
    match key.strip_prefix(part.label.as_str()) {
        Some("") => piece,
        Some(rest) if rest.starts_with('@') => format!("{piece}@{}", encode_folder(&rest[1..])),
        _ => format!("{kind}-@{}", encode_folder(key)),
    }
}

#[cfg(test)]
mod service_tests;
#[cfg(test)]
mod tests;
