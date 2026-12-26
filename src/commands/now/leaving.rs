//! The part of "now" that leaves the computer (D780): the map with no file
//! that is in no commit, and its ages.

use ikarita_core::CoreMap;
use ikarita_git::StatusEntry;
use ikarita_model::Map;

use crate::code_tree::CodeTree;
use crate::commands::{Run, code_map_with_contents};
use crate::description_file::EntryFiles;
use crate::errors::ErrorMessage;
use crate::history::DescriptionAge;
use crate::leaving::{hidden, touches};
use crate::repository::Repository;
use crate::snapshot::CodeLinks;

/// The map that leaves the computer: it names no file of `hidden`.
pub(super) struct Leaving {
    pub map: CoreMap,
    pub code_links: CodeLinks,
    pub ages: Vec<DescriptionAge>,
}

/// The ages of the parts that the map has.
pub(super) fn of_parts(ages: &[DescriptionAge], map: &Map) -> Vec<DescriptionAge> {
    let has = |age: &&DescriptionAge| {
        let parts = &map.parts;
        parts
            .binary_search_by(|part| part.name.cmp(&age.part))
            .is_ok()
    };
    ages.iter().filter(has).cloned().collect()
}

/// The map of now from the tree without the files that must not leave the
/// computer (D780), with the texts of the same description files; `None`
/// when nothing in the map comes from such a file.
pub(super) fn without_hidden(
    run: &Run,
    repository: &Repository,
    now: &CoreMap,
    status: &[StatusEntry],
    texts: &EntryFiles,
) -> Result<Option<CoreMap>, ErrorMessage> {
    let hidden = hidden(now, status);
    if !touches(now, &hidden) {
        return Ok(None);
    }
    let mut code = CodeTree::working(repository);
    code.tree.files.retain(|path| !hidden.contains(path));
    let mut made = code_map_with_contents(&code, run.var("PATH").cloned())?;
    texts.put_into(&mut made, &code)?;
    Ok(Some(made))
}
