//! The local record of the shares that this computer made (14c, "The
//! local record"): `shares.json` in the data folder of the user, with the
//! delete token of each share and never its key. Only the user can read
//! it (folder 700, file 600). Each write takes an exclusive lock, reads,
//! changes, writes a temporary file and renames it, so two commands at the
//! same time lose no record; and removes the records that stopped.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;
use ikarita_share::api::{is_delete_token, is_id};
use serde::{Deserialize, Serialize};

use super::address::Address;
use crate::history::time::parse_utc_time;
use crate::messages::system_message;
use crate::skill::home;
use crate::write::Temporary;

/// The version of the form of `shares.json`.
const FORMAT: u32 = 1;

/// One share of the record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    /// The normalised address of the service.
    pub service: String,
    pub delete_token: String,
    /// RFC 3339 UTC, as the service gave it.
    pub created: String,
    pub expires: String,
    pub repository: String,
    /// The full commit of the snapshot; null with no commit.
    pub commit: Option<String>,
}

impl Entry {
    /// True when `expires` is not after the time, in seconds since 1970.
    #[must_use]
    pub fn stopped(&self, now: i64) -> bool {
        parse_utc_time(&self.expires).is_some_and(|expires| expires <= now)
    }

    /// True when each value has its form.
    fn valid(&self) -> bool {
        is_id(&self.id)
            && Address::parse(&self.service).is_some_and(|address| address.text() == self.service)
            && is_delete_token(&self.delete_token)
            && parse_utc_time(&self.created).is_some()
            && parse_utc_time(&self.expires).is_some()
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Shares {
    format: u32,
    shares: Vec<Entry>,
}

/// Why the record cannot be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordError {
    /// The file is not a record of this form (`shares-damaged`); its
    /// absolute path.
    Damaged(PathBuf),
    /// The data folder is not known: `HOME` is not set.
    NoHome,
    /// The message of the system.
    Failed(String),
}

impl RecordError {
    /// The reason in the warning `record-not-written` (14c, step 8).
    #[must_use]
    pub fn reason(&self) -> String {
        match self {
            RecordError::Damaged(path) => format!("{} is damaged", path.display()),
            RecordError::NoHome => "HOME is not set".to_owned(),
            RecordError::Failed(message) => message.clone(),
        }
    }
}

/// The path of `shares.json` (14c): `~/Library/Application Support/<name>/`
/// on macOS; `$XDG_DATA_HOME/<name>/` when it is an absolute path, else
/// `~/.local/share/<name>/`, elsewhere.
///
/// # Errors
///
/// `NoHome` when `HOME` is not set or is empty.
pub fn record_path(env: &[(OsString, OsString)], folder: &Path) -> Result<PathBuf, RecordError> {
    let home = home(env, folder).ok_or(RecordError::NoHome)?;
    let data = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        env.iter()
            .rev()
            .find(|(key, _)| key == "XDG_DATA_HOME")
            .map(|(_, value)| PathBuf::from(value))
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| home.join(".local/share"))
    };
    Ok(data.join(NAME).join("shares.json"))
}

/// The shares of the record, as the file holds them; none when there is
/// no file.
///
/// # Errors
///
/// `Damaged` for a file that is not a record of this form; `Failed` when
/// it cannot be read.
pub fn read(path: &Path) -> Result<Vec<Entry>, RecordError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(RecordError::Failed(system_message(&error))),
    };
    let damaged = || RecordError::Damaged(path.to_path_buf());
    let shares: Shares = serde_json::from_slice(&bytes).map_err(|_| damaged())?;
    if shares.format != FORMAT || !shares.shares.iter().all(Entry::valid) {
        return Err(damaged());
    }
    Ok(shares.shares)
}

/// Changes the record under its lock: reads it, gives its shares to
/// `change`, removes each share that stopped at `now`, sorts them by
/// `created` (the newest first), and writes it with the mode 600 through a
/// temporary file and a rename. A damaged file is not overwritten.
///
/// # Errors
///
/// `Damaged`, or `Failed` with the message of the system.
pub fn update(
    path: &Path,
    now: i64,
    change: impl FnOnce(&mut Vec<Entry>),
) -> Result<(), RecordError> {
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
    let failed = |error: io::Error| RecordError::Failed(system_message(&error));
    let folder = path.parent().unwrap_or(Path::new("."));
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
        .map_err(failed)?;
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).map_err(failed)?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(folder.join("shares.json.lock"))
        .map_err(failed)?;
    lock.lock().map_err(failed)?;
    let mut shares = read(path)?;
    change(&mut shares);
    shares.retain(|entry| !entry.stopped(now));
    shares.sort_by_key(|entry| std::cmp::Reverse(parse_utc_time(&entry.created)));
    let document = Shares {
        format: FORMAT,
        shares,
    };
    let mut text = serde_json::to_string_pretty(&document)
        .map_err(|error| RecordError::Failed(error.to_string()))?;
    text.push('\n');
    let name = format!(".shares.json.tmp-{}", std::process::id());
    let _ = fs::remove_file(folder.join(&name));
    Temporary::write_named(folder, &name, text.as_bytes(), Some(0o600))
        .and_then(|written| written.rename(path))
        .map_err(failed)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(failed)?;
    // The lock ends when the file of the lock closes.
    drop(lock);
    Ok(())
}

#[cfg(test)]
mod tests;
