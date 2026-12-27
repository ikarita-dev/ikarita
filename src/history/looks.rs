//! The looks (13a, "The looks"): the file `<common>/<name>/looks`, which
//! all worktrees of a clone share, its format, and the one function that
//! records a look under a lock, so that two runs at the same time lose no
//! look and never break the file.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use ikarita_model::NAME;

use super::time::{parse_utc_time, utc_time};
use crate::guarded::read_kept;
use crate::messages::system_message;

/// At most this many looks.
const MOST: usize = 200;
/// How long a record tries to take the lock, and how often.
const LOCK_WAIT: Duration = Duration::from_secs(2);
const LOCK_STEP: Duration = Duration::from_millis(50);

/// One look: the full commit of `HEAD`, and the time in seconds since
/// 1970, UTC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub commit: String,
    pub time: i64,
}

/// The first line of the file.
fn header() -> String {
    format!("{NAME} looks 1")
}

/// The folder of the tool in the common git folder.
#[must_use]
pub fn tool_folder(common: &Path) -> PathBuf {
    common.join(NAME)
}

/// True for a full commit: 40 or 64 lowercase hexadecimal digits.
#[must_use]
pub fn is_full_commit(text: &str) -> bool {
    matches!(text.len(), 40 | 64)
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// The looks of a text, the oldest first. A line that has not the form is
/// ignored; with no header, there is no look. A commit in more than one
/// line keeps only its last line.
#[must_use]
pub fn parse_looks(text: &str) -> Vec<Look> {
    let mut lines = text.split_terminator('\n');
    if lines.next() != Some(header().as_str()) {
        return Vec::new();
    }
    let mut looks: Vec<Look> = Vec::new();
    for line in lines {
        let Some((commit, time)) = line.split_once(' ') else {
            continue;
        };
        let Some(time) = parse_utc_time(time) else {
            continue;
        };
        if !is_full_commit(commit) {
            continue;
        }
        looks.retain(|look| look.commit != commit);
        looks.push(Look {
            commit: commit.to_owned(),
            time,
        });
    }
    looks
}

/// The text of the file of the looks.
#[must_use]
pub fn render_looks(looks: &[Look]) -> String {
    let mut text = header();
    text.push('\n');
    for look in looks {
        text.push_str(&format!("{} {}\n", look.commit, utc_time(look.time)));
    }
    text
}

/// The looks of the clone, the oldest first; none when the file does not
/// exist or cannot be read.
#[must_use]
pub fn read_looks(common: &Path) -> Vec<Look> {
    read_kept(&tool_folder(common).join("looks"))
        .map(|bytes| parse_looks(&String::from_utf8_lossy(&bytes)))
        .unwrap_or_default()
}

/// The reason of a failure of a step: the path and the message of the
/// system, without its number.
fn reason(path: &Path, error: &io::Error) -> String {
    format!(
        "{} cannot be written ({})",
        path.display(),
        system_message(error)
    )
}

/// Takes the exclusive lock of the file: tries again each 50 ms, for at
/// most 2 seconds.
fn take_lock(file: &File) -> Result<(), String> {
    let start = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::WouldBlock) if start.elapsed() < LOCK_WAIT => sleep(LOCK_STEP),
            Err(TryLockError::WouldBlock) => {
                return Err("the file of the looks is locked by another run".to_owned());
            }
            Err(TryLockError::Error(error)) => {
                return Err(format!(
                    "the file of the looks cannot be locked ({})",
                    system_message(&error)
                ));
            }
        }
    }
}

/// Records a look at the commit (13a, "How a look is written"): the steps
/// 1 to 5, under the lock of `looks.lock`. The commit is a full commit of
/// `HEAD`; `time` is in seconds since 1970.
///
/// # Errors
///
/// The reason, for the line `look-not-recorded`, when a step fails; then
/// the file of the looks did not change.
pub fn record(common: &Path, commit: &str, time: i64) -> Result<(), String> {
    let folder = tool_folder(common);
    fs::create_dir_all(&folder).map_err(|error| reason(&folder, &error))?;
    let lock_path = folder.join("looks.lock");
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_path)
        .map_err(|error| reason(&lock_path, &error))?;
    take_lock(&lock)?;
    let path = folder.join("looks");
    let mut looks = match read_kept(&path) {
        Ok(bytes) => parse_looks(&String::from_utf8_lossy(&bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(reason(&path, &error)),
    };
    looks.retain(|look| look.commit != commit);
    looks.push(Look {
        commit: commit.to_owned(),
        time,
    });
    let extra = looks.len().saturating_sub(MOST);
    looks.drain(..extra);
    let temporary = folder.join(format!("looks.tmp-{}", std::process::id()));
    let written = write_synced(&temporary, render_looks(&looks).as_bytes())
        .and_then(|()| fs::rename(&temporary, &path));
    if let Err(error) = written {
        let _ = fs::remove_file(&temporary);
        return Err(reason(&path, &error));
    }
    // The lock is released when the file closes; the lock file stays.
    drop(lock);
    Ok(())
}

/// Writes the bytes to a new file and flushes it to the disk.
fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}
