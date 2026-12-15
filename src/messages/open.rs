//! The messages of `open` (10d, "The messages of open"): `bad-position`,
//! `no-cache-folder`, `out-is-folder` and `out-in-map-folder`. The
//! messages of the compared point are in `history`.

use ikarita_core::map_folder;
use ikarita_model::NAME;

use super::whole;
use crate::errors::ErrorMessage;

/// `bad-position`: a position that fails a step of "The position text"
/// (10a), with the text as the person gave it (14c).
#[must_use]
pub fn bad_position(text: &str, reason: &str) -> ErrorMessage {
    whole(
        "bad-position",
        format!("the position '{text}' is not valid: {reason}."),
    )
}

/// `no-cache-folder`: `HOME` is not set (10c, "The page file").
#[must_use]
pub fn no_cache_folder() -> ErrorMessage {
    whole(
        "no-cache-folder",
        "the cache folder of the user cannot be found, because HOME is not set. Set HOME, or write the page with --out <file>.".to_owned(),
    )
}

/// `out-is-folder`: `--out` names a folder; `path` as the person gave it.
#[must_use]
pub fn out_is_folder(path: &str) -> ErrorMessage {
    whole(
        "out-is-folder",
        format!(
            "--out names a folder: {path}. Give the path of a file, for example --out map.html."
        ),
    )
}

/// `out-in-map-folder`: `--out` is inside the map folder of this
/// repository.
#[must_use]
pub fn out_in_map_folder() -> ErrorMessage {
    whole(
        "out-in-map-folder",
        format!(
            "--out cannot write in {}/: {NAME} owns this folder. Choose a file outside it.",
            map_folder()
        ),
    )
}
