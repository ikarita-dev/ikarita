//! Where `open` writes the page (10c, "The page file" and "--out"): the
//! cache folder of the user and the name of the page, the write with a
//! temporary file and a rename, the cleanup of old pages, and the checks
//! and the write of `--out`.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime};

use ikarita_core::map_folder;
use ikarita_model::NAME;
use sha2::{Digest, Sha256};

use crate::errors::ErrorMessage;
use crate::messages::{no_cache_folder, out_in_map_folder, out_is_folder, write_failed};
use crate::skill::home;
use crate::write::Temporary;

/// A page older than this is deleted after a write (10c).
const OLD_PAGE: Duration = Duration::from_secs(30 * 24 * 3600);

/// The folder of the pages in the cache folder of the user (10c).
///
/// # Errors
///
/// `no-cache-folder` when `HOME` is not set or is empty.
pub fn pages_folder(env: &[(OsString, OsString)], folder: &Path) -> Result<PathBuf, ErrorMessage> {
    let home = home(env, folder).ok_or_else(no_cache_folder)?;
    let cache = if cfg!(target_os = "macos") {
        home.join("Library/Caches")
    } else {
        env.iter()
            .rev()
            .find(|(key, _)| key == "XDG_CACHE_HOME")
            .map(|(_, value)| PathBuf::from(value))
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| home.join(".cache"))
    };
    Ok(cache.join(NAME).join("pages"))
}

/// The name of the page of a root (10c): `<name>-<hash>.html`.
#[must_use]
pub fn page_name(root: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let resolved = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let last = resolved
        .file_name()
        .map(|name| name.as_bytes().to_vec())
        .unwrap_or_default();
    let mut name: String = last
        .iter()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-' => char::from(*byte),
            _ => '_',
        })
        .collect();
    name.truncate(60);
    let digest = Sha256::digest(resolved.as_os_str().as_bytes());
    let hash: String = digest[..6]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{name}-{hash}.html")
}

/// Writes the page into the folder of the pages: the folders with the
/// mode 700, the page with the mode 600 through `.<name>.tmp-<pid>` and a
/// rename; then deletes each page older than 30 days. Gives the absolute
/// path of the page.
///
/// # Errors
///
/// `write-failed`.
pub fn write_page(pages: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, ErrorMessage> {
    let path = pages.join(name);
    write_private(&path, bytes).map_err(|error| write_failed(&path.to_string_lossy(), &error))?;
    remove_old_pages(pages, SystemTime::now());
    Ok(path)
}

/// Writes a file that only this user can read, in a folder that only this
/// user can open.
///
/// # Errors
///
/// The error of the system.
pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(io::ErrorKind::InvalidInput.into());
    };
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let temporary = format!(".{}.tmp-{}", name.to_string_lossy(), std::process::id());
    Temporary::write_named(folder, &temporary, bytes, Some(0o600))
        .and_then(|written| written.rename(path))
}

/// Deletes each file `*.html` and `*.server` of the folder whose modification time is
/// older than 30 days. A file that cannot be deleted stays.
fn remove_old_pages(pages: &Path, now: SystemTime) {
    let Ok(entries) = fs::read_dir(pages) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let old = entry
            .metadata()
            .ok()
            .filter(fs::Metadata::is_file)
            .and_then(|meta| meta.modified().ok())
            .and_then(|modified| now.duration_since(modified).ok())
            .is_some_and(|age| age > OLD_PAGE);
        if old
            && path
                .extension()
                .is_some_and(|extension| extension == "html" || extension == "server")
        {
            let _ = fs::remove_file(path);
        }
    }
}

/// The file of `--out`, from the current folder, checked before the map
/// is made: not a folder, and not inside the map folder of the root.
///
/// # Errors
///
/// `out-is-folder` or `out-in-map-folder`.
pub fn out_file(folder: &Path, out: &str, root: &Path) -> Result<PathBuf, ErrorMessage> {
    let path = clean(&folder.join(out));
    if out.ends_with('/') || path.is_dir() {
        return Err(out_is_folder(out));
    }
    let map = clean(&root.join(map_folder()));
    let real_map = map.canonicalize().unwrap_or_else(|_| map.clone());
    let real_parent = path
        .parent()
        .and_then(|parent| parent.canonicalize().ok())
        .map(|parent| parent.join(path.file_name().unwrap_or_default()));
    let inside = |file: &Path| file.starts_with(&map) || file.starts_with(&real_map);
    if inside(&path) || real_parent.as_deref().is_some_and(inside) {
        return Err(out_in_map_folder());
    }
    Ok(path)
}

/// Writes the page to the file of `--out` through a temporary file in the
/// same folder and a rename, with the normal mode of a new file (10c).
///
/// # Errors
///
/// `write-failed` (also when the folder of the file does not exist).
pub fn write_out(path: &Path, out: &str, bytes: &[u8]) -> Result<(), ErrorMessage> {
    let folder = path.parent().unwrap_or(Path::new("/"));
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let temporary = format!(".{name}.tmp-{}", std::process::id());
    Temporary::write_named(folder, &temporary, bytes, None)
        .and_then(|written| written.rename(path))
        .map_err(|error| write_failed(out, &error))
}

/// The path without `.` and with each `..` applied to the name before it,
/// with no look at the disk.
fn clean(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests;
