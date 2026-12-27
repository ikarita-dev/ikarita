//! Save and Commit of a description in the page (29c, D524, D525): `POST /description` writes one entry, `POST /commit` commits its one file. The page sends a stable name; the server finds the file (23b, rule 5).

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use ikarita_core::{entry_text, revision};
use ikarita_git::Git;
use ikarita_git::{CommitError, Committed};
use ikarita_model::{Map, NAME, Role};
use serde_json::{Value, json};

use super::http::Answer;
use super::routes::error;
use crate::description_file::{EntryFiles, Homes, Moment, Working, label_of, person};
use crate::errors::ErrorMessage;
use crate::guarded::read_inside;
use crate::messages::of_git;
use crate::repository::Repository;
use crate::shown::shown;
use crate::snapshot::DescriptionFiles;
use crate::snapshot_map::{DescriptionData, People};

/// The most bytes of the body of `POST /description` and `POST /commit`
/// (29c, "The limits"): the longest text with each character escaped,
/// the name and the revision.
pub const BODY: usize = 16 * 1024;

/// The most lines of git in the answer of a failed commit.
const LINES: usize = 5;

/// The most characters of the label in the message of a commit.
const LABEL: usize = 100;

/// What Save and Commit need: the repository of the page.
pub struct Editor {
    /// The root of the repository.
    root: PathBuf,
    env: Vec<(OsString, OsString)>,
    /// One Save or Commit at a time.
    turn: Mutex<()>,
}

/// The revision of a description file, `none` with no file, or
/// `not-readable` for a symbolic link and each other file that the tool does
/// not read: Save then says why.
#[must_use]
pub fn revision_of(root: &Path, file: &str) -> String {
    match read_inside(root, file) {
        Ok(bytes) => revision(&bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => "none".to_owned(),
        Err(_) => "not-readable".to_owned(),
    }
}

/// The answer to a failure of the tool.
fn failed(failure: &ErrorMessage) -> Answer {
    let status = if failure.code == "descriptions-bad" {
        409
    } else {
        500
    };
    error(status, failure.code, &failure.message)
}

impl Editor {
    /// The editor of the repository at the root, with the environment of
    /// the command.
    #[must_use]
    pub fn new(root: PathBuf, env: Vec<(OsString, OsString)>) -> Editor {
        Editor {
            root,
            env,
            turn: Mutex::new(()),
        }
    }

    fn repository(&self) -> Result<Repository, ErrorMessage> {
        Repository::open(&self.root, &self.env)
    }

    /// The description file of each App of the map, and of the parts with
    /// no App (29c, "Save"). `None` when git fails.
    #[must_use]
    pub fn files(&self, map: &Map) -> Option<DescriptionFiles> {
        let homes = Homes::of(map);
        let files: BTreeMap<&str, &str> = map
            .parts
            .iter()
            .filter(|part| part.parent.is_none())
            .filter_map(|part| {
                let app = part.role == Role::App;
                let name = if app { part.name.as_str() } else { "" };
                Some((name, homes.file(part.name.as_str())?))
            })
            .collect();
        let paths: Vec<String> = files.values().map(|file| (*file).to_owned()).collect();
        // Each load of the page asks this. So it is one call of git, and not
        // the opening of the repository, which lists all its files.
        let git = Git::find(&self.env, &self.root).ok()?;
        let ignored = git.ignored(&self.root, &paths).ok()?;
        Some(
            files
                .into_iter()
                .map(|(name, file)| {
                    let row = (
                        file.to_owned(),
                        revision_of(&self.root, file),
                        ignored.iter().any(|path| path == file),
                    );
                    (name.to_owned(), row)
                })
                .collect(),
        )
    }

    /// `POST /description`: `{ part, text, base }`. `file` gives the
    /// description file of a part of the page; no other name is answered.
    /// Gives the answer, and true when a file changed.
    pub fn save(&self, body: &[u8], file: impl Fn(&str) -> Option<String>) -> (Answer, bool) {
        let value: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        let (Some(name), Some(text), Some(base)) = (
            value["part"].as_str(),
            value["text"].as_str(),
            value["base"].as_str(),
        ) else {
            return (
                error(400, "usage", "The request has no part, text and base."),
                false,
            );
        };
        let Some(file) = file(name) else {
            return (Answer::empty(404), false);
        };
        let text = match entry_text(text) {
            Ok(text) => text,
            Err(rule) => return (error(400, "describe-bad-text", rule), false),
        };
        let _turn = self.turn.lock().unwrap_or_else(PoisonError::into_inner);
        match self.write(name, &text, (&file, base)) {
            Ok(answer) => {
                let saved = answer.status == 200;
                (answer, saved)
            }
            Err(failure) => (failed(&failure), false),
        }
    }

    fn write(
        &self,
        name: &str,
        text: &str,
        (file, base): (&str, &str),
    ) -> Result<Answer, ErrorMessage> {
        let repository = self.repository()?;
        let path = self
            .env
            .iter()
            .rev()
            .find(|(key, _)| key == "PATH")
            .map(|(_, value)| ikarita_exec::search_path(value, &self.root));
        // A file that changed after the page loaded is never written over.
        if revision_of(&self.root, file) != base {
            return Ok(self.changed(&repository, name));
        }
        let mut working = Working::read(&repository, path)?;
        let map = working.made.map.clone();
        let Some(part) = map.parts.iter().find(|part| part.name.as_str() == name) else {
            return Ok(gone());
        };
        if Homes::of(&map).file(name) != Some(file) {
            return Ok(gone());
        }
        let by = person(repository.git(), &repository.root);
        let when = Moment::now(repository.git(), &repository.root)?;
        let code = working.hashes(&[part])?.remove(0);
        working.put(part, text, code, (&by, &when));
        // The map takes time: look again just before the write.
        if revision_of(&self.root, file) != base {
            return Ok(self.changed(&repository, name));
        }
        working.write()?;
        working.all.put_into(&mut working.made, &working.code)?;
        Ok(Answer::json(
            200,
            &json!({
                "file": file,
                "revision": revision_of(&self.root, file),
                "ignored": is_ignored(&repository, file)?,
                "description": described(&working.made.map, name),
            }),
        ))
    }

    /// 409: the file changed after the page loaded, with the entry of the
    /// part now.
    fn changed(&self, repository: &Repository, name: &str) -> Answer {
        let entry = EntryFiles::load_all(&self.root, &repository.paths)
            .ok()
            .and_then(|(all, _)| {
                let file = all.files.values().find_map(|file| file.entries.get(name))?;
                Some(json!({ "text": file.entry.text, "by": file.entry.by, "at": file.entry.at }))
            });
        Answer::json(
            409,
            &json!({
                "error": {
                    "code": "description-changed",
                    "message": "Someone changed this description file after the page loaded (for example an agent). Your text is not saved. Copy it, then reload the page.",
                },
                "entry": entry,
            }),
        )
    }

    /// `POST /commit`: `{ part }`. Commits only the description file of the
    /// part; the hook adds the pages of the map.
    pub fn commit(&self, body: &[u8], map: &Map, file: impl Fn(&str) -> Option<String>) -> Answer {
        let value: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        let name = value["part"].as_str().unwrap_or_default();
        let part = map.parts.iter().find(|part| part.name.as_str() == name);
        let (Some(part), Some(file)) = (part, file(name)) else {
            return Answer::empty(404);
        };
        let _turn = self.turn.lock().unwrap_or_else(PoisonError::into_inner);
        match self.commit_file(&label_of(part, &self.root), &file) {
            Ok(answer) => answer,
            Err(failure) => failed(&failure),
        }
    }

    fn commit_file(&self, label: &str, file: &str) -> Result<Answer, ErrorMessage> {
        let repository = self.repository()?;
        let (git, root) = (repository.git(), &repository.root);
        let refuse = |code: &str, message: &str| Ok(error(409, code, message));
        if let Some(word) = git.waiting(root).map_err(|error| of_git(&error))? {
            return refuse(
                "commit-waits",
                &format!("A {word} is in progress. Commit the description file with the {word}."),
            );
        }
        if is_ignored(&repository, file)? {
            return refuse(
                "descriptions-ignored",
                "git ignores this description file, so there is nothing to commit. The text is only on this computer.",
            );
        }
        let one = [file.to_owned()];
        if EntryFiles::load(root, &one).is_err() {
            return refuse(
                "descriptions-bad",
                "The description file has a merge conflict or an error. Repair it, then reload the page.",
            );
        }
        if !root.join(file).is_file() || git.same_as_head(root, file).map_err(|e| of_git(&e))? {
            return refuse(
                "nothing-to-commit",
                "Nothing to commit: the description file is the same as in the last commit.",
            );
        }
        let label: String = shown(label).chars().take(LABEL).collect();
        let message = format!("docs: describe {label}");
        Ok(match git.commit_only(root, file, &message) {
            Ok(made) => Answer::json(200, &committed(&made, &message)),
            Err(CommitError::Identity) => error(
                500,
                "commit-identity",
                "git does not know who you are. Run git config user.name and git config user.email, then click Commit again.",
            ),
            Err(CommitError::Hook(lines)) => refused("A git hook stopped the commit:", &lines),
            Err(CommitError::Git(failure)) => {
                let failure = of_git(&failure);
                let mut lines = vec![failure.reason];
                lines.extend(failure.details);
                refused("git could not commit:", &lines)
            }
        })
    }
}

/// True when git ignores the file; a file that git tracks is never ignored
/// (29a, D593).
fn is_ignored(repository: &Repository, file: &str) -> Result<bool, ErrorMessage> {
    Ok(!repository.ignored(&[file.to_owned()])?.is_empty())
}

/// The part is on the page, but not in the code of now.
fn gone() -> Answer {
    error(
        409,
        "part-gone",
        &format!(
            "The code changed, and this part is no longer at this place. Your text is not saved. Copy it, then run {NAME} open again."
        ),
    )
}

/// The description of a part as the data of the page has it.
fn described(map: &Map, name: &str) -> Value {
    map.parts
        .iter()
        .find(|part| part.name.as_str() == name)
        .and_then(|part| part.description.as_ref())
        .and_then(|text| serde_json::to_value(DescriptionData::of(text, People::Shown)).ok())
        .unwrap_or(Value::Null)
}

/// The answer to a commit: its message, and what the person must know.
fn committed(made: &Committed, message: &str) -> Value {
    let short = made.commit.get(..7).unwrap_or(&made.commit);
    let mut words = format!("Committed as {short}: {message}.");
    if made.detached {
        words.push_str(" You are not on a branch.");
    }
    // The hook never stops a commit: its line says what it did not do.
    let old = format!("{NAME}: the map was not updated");
    if made.said.lines().any(|line| line.starts_with(&old)) {
        words.push_str(&format!(
            " The pages of the map are not in it: run {NAME} map, then commit."
        ));
    }
    json!({ "commit": made.commit, "message": words })
}

/// A failure of git, with its first lines.
fn refused(sentence: &str, lines: &[String]) -> Answer {
    let lines: Vec<String> = lines.iter().take(LINES).map(|line| shown(line)).collect();
    Answer::json(
        500,
        &json!({ "error": { "code": "commit-failed", "message": sentence, "lines": lines } }),
    )
}
