//! The part that a person or an agent names (29b, `<part>`): a stable name, or a path from the root of the repository.

use ikarita_core::part_folder;
use ikarita_model::{Map, Part, Role};

/// Why a text names no part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotFound {
    Unknown,
    /// The stable names of the parts of the path.
    Ambiguous(Vec<String>),
}

/// True when the path is the code of the part: its file, or the folder of
/// an App, a folder part or a folder of files.
fn is_at(part: &Part, path: &str) -> bool {
    let file = part.role.is_code() && part.span.is_none() && part.code.path == path;
    let folder = if part.name.key_is_path() {
        part.name.key() == path
    } else {
        part.role == Role::App && {
            let folder = part_folder(part).join("/");
            folder == path || (folder.is_empty() && path == ".")
        }
    };
    file || folder
}

/// The part of a stable name or of a path.
///
/// # Errors
///
/// `NotFound`.
pub fn find<'m>(map: &'m Map, text: &str) -> Result<&'m Part, NotFound> {
    if let Some(part) = map.parts.iter().find(|part| part.name.as_str() == text) {
        return Ok(part);
    }
    let path = text.strip_prefix("./").unwrap_or(text);
    let path = match path.trim_end_matches('/') {
        "" => ".",
        path => path,
    };
    let found: Vec<&Part> = map.parts.iter().filter(|part| is_at(part, path)).collect();
    match found.as_slice() {
        [] => Err(NotFound::Unknown),
        [part] => Ok(part),
        many => Err(NotFound::Ambiguous(
            many.iter()
                .map(|part| part.name.as_str().to_owned())
                .collect(),
        )),
    }
}

/// The text that names the part in a command: the path of its code when it
/// is the path of only this part, else its stable name.
#[must_use]
pub fn argument_of<'m>(map: &'m Map, part: &'m Part) -> &'m str {
    match find(map, &part.code.path) {
        Ok(found) if found.name == part.name => &part.code.path,
        _ => part.name.as_str(),
    }
}
