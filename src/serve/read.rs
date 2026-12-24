//! The text of one file for the page of the local server (34a): the
//! request names a file, the server looks for that exact name in the list
//! of files of the map, then opens it with no symbolic link followed. Each
//! file can be hostile: it is text for the page, never HTML.

mod html;
mod links;
mod markdown;
#[cfg(test)]
mod markdown_tests;
mod secret;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::os::fd::OwnedFd;
use std::path::PathBuf;

use ikarita_model::NAME;
use rustix::fs::{AtFlags, FileType, Mode, OFlags, openat, readlinkat, statat};
use serde_json::{Value, json};

use super::http::Answer;
use super::routes::error;

/// The most bytes of a file that the page shows.
pub const LIMIT: u64 = 1_000_000;

const NOT_LISTED: &str =
    "This file is not in the list of files of the map. Open the map again to see the files of now.";
const GONE: &str = "This file is not there any more. Open the map again to see the files of now.";
const LARGE: &str = "This file is larger than 1 MB, so its text does not show here.";
const NOT_TEXT: &str = "This file is not text in UTF-8, so it does not show here.";
const NOT_A_FILE: &str = "This is not a file with text.";
const LINK: &str =
    "This is a link to a place that is not a file of the map, so it is not followed.";

/// The files that the page can show.
pub struct Reader {
    root: PathBuf,
    files: HashSet<String>,
}

/// What is at the path of a listed file.
enum Found {
    Text(String),
    /// A symbolic link, with its text.
    Link(String),
    Refused(Answer),
}

fn refused(code: &str, message: &str) -> Found {
    Found::Refused(error(422, code, message))
}

impl Reader {
    /// The reader of the files `paths` of the repository at `root`: each
    /// path that git gives, as in the list "Parts".
    #[must_use]
    pub fn new(root: PathBuf, paths: &[String]) -> Self {
        Reader {
            root,
            files: paths.iter().cloned().collect(),
        }
    }

    /// The answer to `POST /read` with the body `{ "file": <name> }`.
    #[must_use]
    pub fn answer(&self, body: &[u8]) -> Answer {
        let body: Option<Value> = serde_json::from_slice(body).ok();
        let Some(name) = body.as_ref().and_then(|body| body.get("file")?.as_str()) else {
            return error(400, "bad-request", "The request names no file.");
        };
        // The name from the list, never the one of the request.
        let Some(name) = self.files.get(name) else {
            return error(404, "not-listed", NOT_LISTED);
        };
        match self.find(name) {
            Found::Text(text) => self.shown(name, &text),
            Found::Refused(answer) => answer,
            // One step only, and only to a file of the list.
            Found::Link(target) => {
                let target = links::join(links::folder(name), &target)
                    .and_then(|path| self.files.get(&path))
                    .filter(|path| self.is_real(name, path));
                let Some(target) = target else {
                    return error(422, "link", LINK);
                };
                match self.find(target) {
                    Found::Text(text) => self.shown(target, &text),
                    Found::Refused(answer) => answer,
                    Found::Link(_) => error(422, "link", LINK),
                }
            }
        }
    }

    /// True when the link at `name` really goes to `target`, and no other
    /// link is on the way.
    fn is_real(&self, name: &str, target: &str) -> bool {
        let real = |path: PathBuf| path.canonicalize().ok();
        let root = real(self.root.clone());
        root.is_some_and(|root| real(self.root.join(name)) == Some(root.join(target)))
    }

    /// Reads a file of the list, from the root down: no name of the path
    /// is followed when it is a symbolic link.
    fn find(&self, name: &str) -> Found {
        if secret::is_secret(name) {
            return refused(
                "secret",
                &format!(
                    "{NAME} does not show this kind of file, because it usually holds a password or a key."
                ),
            );
        }
        self.read(name)
            .unwrap_or_else(|_| Found::Refused(error(404, "gone", GONE)))
    }

    fn read(&self, name: &str) -> std::io::Result<Found> {
        let folder_flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        let mut folder: OwnedFd = rustix::fs::open(&self.root, folder_flags, Mode::empty())?;
        let mut steps: Vec<&str> = name.split('/').collect();
        let last = steps.pop().unwrap_or_default();
        for step in steps {
            folder = openat(
                &folder,
                step,
                folder_flags | OFlags::NOFOLLOW,
                Mode::empty(),
            )?;
        }
        // The type before the open: no open of a socket or a device.
        let stat = statat(&folder, last, AtFlags::SYMLINK_NOFOLLOW)?;
        match FileType::from_raw_mode(stat.st_mode) {
            FileType::RegularFile => {}
            FileType::Symlink => {
                let target = readlinkat(&folder, last, Vec::new())?;
                return Ok(target
                    .into_string()
                    .map_or_else(|_| refused("link", LINK), Found::Link));
            }
            _ => return Ok(refused("not-a-file", NOT_A_FILE)),
        }
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let file = File::from(openat(&folder, last, flags, Mode::empty())?);
        if !file.metadata()?.is_file() {
            return Ok(refused("not-a-file", NOT_A_FILE));
        }
        let mut bytes = Vec::new();
        file.take(LIMIT + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > LIMIT {
            return Ok(refused("large", LARGE));
        }
        Ok(match String::from_utf8(bytes) {
            Ok(text) if !text.contains('\0') => Found::Text(text),
            _ => refused("not-text", NOT_TEXT),
        })
    }

    /// The answer with the text: the tree of a Markdown file, else the text.
    fn shown(&self, name: &str, text: &str) -> Answer {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let text = text.replace("\r\n", "\n");
        let mut value = json!({ "file": name });
        if markdown::is_markdown(name) {
            match markdown::tree(&text, |to| links::link(name, to, &self.files)) {
                Ok(tree) => {
                    value["tree"] = tree;
                    return Answer::json(200, &value);
                }
                Err(note) => value["note"] = json!(note),
            }
        }
        value["text"] = json!(text);
        Answer::json(200, &value)
    }
}
