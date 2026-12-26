//! The routes of the local server and its safety rules (23b, D348): the
//! `Host`, the key, the `Origin`, `OPTIONS`, no path from the request.

use std::sync::Mutex;

use serde_json::json;

use super::describe::{BODY as DESCRIPTION_BODY, Editor};
use super::door::{Door, Opens, closed};
use super::http::{Answer, Request};
use super::read::Reader;
use super::signs::Signs;
use crate::description_file::Homes;
use crate::position::decode;
use crate::sharing::client::{self, Failure};
use crate::snapshot::DescriptionFiles;

/// The most bytes of the body of `POST /share`: the largest locked share
/// (D142).
pub const SHARE_BODY: usize = 2 * 1024 * 1024;

/// A call of the share service that the page asks for (D349).
pub enum Call<'a> {
    Post {
        days: u32,
        hash: &'a str,
        locked: &'a [u8],
    },
    Delete {
        id: &'a str,
        token: &'a str,
    },
}

/// The function that makes a call of the share service.
pub type Forward = Box<dyn Fn(Call) -> Result<client::Answer, Failure> + Send + Sync>;

/// The page made again with the description files of now; `None` when it
/// cannot be made: then the old page stays.
pub type Remake<'a> = Box<dyn Fn(&DescriptionFiles) -> Option<String> + Send + Sync + 'a>;

/// The function that compares the addresses at a change and before it.
pub type Differs<'a> = Box<dyn Fn(&str) -> Option<serde_json::Value> + Send + Sync + 'a>;

/// The age of the description of one part (null for none), or with no part all ages of the
/// map that leaves the computer (13b).
pub type Ages<'a> = Box<dyn Fn(Option<&str>) -> serde_json::Value + Send + Sync + 'a>;

/// What the server serves.
pub struct Site<'a> {
    pub port: u16,
    /// The key of the page: 64 hexadecimal digits.
    pub key: String,
    /// The address of the page (23c).
    pub door: Door,
    /// The page, with the descriptions of `files`.
    pub page: Mutex<String>,
    /// The description files of the page (29c).
    pub files: Mutex<DescriptionFiles>,
    /// The content policy of the page.
    pub policy: String,
    /// The files of the edit of a description and of the text of a
    /// file (D526, 34a).
    pub view: Vec<ikarita_view::served::ServedFile>,
    pub forward: Forward,
    /// Save and Commit of a description (29c).
    pub editor: Editor,
    /// The text of a file (34a).
    pub reader: Reader,
    /// The map of the page, for the names of its parts.
    pub map: ikarita_model::Map,
    pub remake: Remake<'a>,
    /// The reasons of the changes (36a). They are data: the key guards them.
    pub reasons: Box<dyn Fn() -> serde_json::Value + Send + Sync + 'a>,
    /// What is different for the addresses in one change (36b): data too.
    pub differs: Differs<'a>,
    /// Data too, and git calls: only for a part of the map.
    pub ages: Ages<'a>,
    /// Where the code makes each table (36b).
    pub tables: serde_json::Value,
    /// The signs of life of the pages (23c).
    pub signs: Signs,
    /// True for a server with no terminal: a new one of the same repository
    /// can stop it, with the key.
    pub stops: bool,
}

/// The path that stops a server with no terminal. It has the name of the
/// tool: another program can have the port.
#[must_use]
pub fn stop_path() -> String {
    format!("/{}/stop", ikarita_model::NAME)
}

/// The most bytes of the body of a request to the path.
#[must_use]
pub fn body_limit(method: &str, path: &str) -> usize {
    match (method, path) {
        ("POST", "/description" | "/commit" | "/read") => DESCRIPTION_BODY,
        ("POST", "/share") => SHARE_BODY,
        _ => 0,
    }
}

/// True when the two texts are equal, in a time that does not depend on
/// where they differ.
pub(super) fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

fn found(data: Option<serde_json::Value>) -> Answer {
    data.map_or_else(|| Answer::empty(404), |data| Answer::json(200, &data))
}

/// The JSON error of an answer.
pub(super) fn error(status: u16, code: &str, message: &str) -> Answer {
    Answer::json(
        status,
        &json!({ "error": { "code": code, "message": message } }),
    )
}

impl Site<'_> {
    /// The answer to one request.
    #[must_use]
    pub fn answer(&self, request: &Request) -> Answer {
        let here = format!("127.0.0.1:{}", self.port);
        if request.header("host") != Some(here.as_str()) {
            return Answer::empty(421);
        }
        if request.method == "OPTIONS" {
            return Answer::empty(405);
        }
        if request.method == "GET" {
            match self.door.opens(&request.path) {
                Opens::Page => return self.page(),
                Opens::Next(path) => {
                    return Answer {
                        next: Some(path),
                        ..Answer::empty(303)
                    };
                }
                Opens::Nothing => return closed(),
                Opens::Other => {}
            }
        }
        // These files hold no data: no key (D391, D526).
        let file = self.view.iter().find(|file| file.path == request.path);
        if let (Some(file), "GET") = (file, request.method.as_str()) {
            return Answer {
                kind: file.kind,
                body: file.text.clone().into_bytes(),
                ..Answer::empty(200)
            };
        }
        if !request
            .header(&format!("x-{}", header("key")))
            .is_some_and(|key| same(key, &self.key))
        {
            return Answer::empty(403);
        }
        let origin = format!("http://{here}");
        if matches!(request.method.as_str(), "POST" | "DELETE")
            && request.has("origin")
            && request.header("origin") != Some(origin.as_str())
        {
            return Answer::empty(403);
        }
        self.signs.sign();
        let path = request.path.as_str();
        if self.stops && request.method == "POST" && path == stop_path() {
            self.signs.end();
            return Answer::empty(204);
        }
        match (request.method.as_str(), path) {
            ("POST", "/description") => {
                let (answer, saved) = self.editor.save(&request.body, |part| self.file_of(part));
                if saved {
                    self.refresh();
                }
                answer
            }
            ("POST", "/commit") => self
                .editor
                .commit(&request.body, &self.map, |part| self.file_of(part)),
            ("GET", "/reasons") => Answer::json(200, &(self.reasons)()),
            ("GET", _) if path.starts_with("/differs/") => {
                found((self.differs)(&path["/differs/".len()..]))
            }
            ("GET", "/ages") => found(Some((self.ages)(None))),
            ("GET", _) if path.starts_with("/age/") => {
                let name = decode(&path["/age/".len()..]);
                let part = name
                    .filter(|name| self.map.parts.iter().any(|part| part.name.as_str() == name));
                found(part.map(|name| (self.ages)(Some(&name))))
            }
            ("GET", "/here") => Answer::empty(204),
            ("GET", "/tables") => Answer::json(200, &self.tables),
            ("POST", "/read") => self.reader.answer(&request.body),
            ("POST", "/share") => self.share_post(request),
            ("DELETE", _) if path.starts_with("/share/") => {
                self.share_delete(&path["/share/".len()..], request)
            }
            _ => Answer::empty(404),
        }
    }

    /// The page, with the description files of now.
    fn page(&self) -> Answer {
        self.refresh();
        self.signs.open();
        Answer {
            kind: "text/html; charset=utf-8",
            body: lock(&self.page).clone().into_bytes(),
            policy: self.policy.clone(),
            ..Answer::empty(200)
        }
    }

    /// The description file of a part of the page: the only paths that
    /// Save and Commit write.
    fn file_of(&self, part: &str) -> Option<String> {
        Homes::of(&self.map).file(part).map(str::to_owned)
    }

    /// Makes the page again when a description file of the disk is not the
    /// one of the page, so a reload shows the text of an agent or of a Save
    /// (29c, "Save").
    fn refresh(&self) {
        let Some(now) = self.editor.files(&self.map) else {
            return;
        };
        let mut files = lock(&self.files);
        if *files == now {
            return;
        }
        if let Some(page) = (self.remake)(&now) {
            *lock(&self.page) = page;
            *files = now;
        }
    }

    /// `POST /share`: the locked bytes to the share service (D349).
    fn share_post(&self, request: &Request) -> Answer {
        let days = request
            .header(&header("days"))
            .and_then(|days| days.parse::<u32>().ok());
        let hash = request.header(&header("delete-hash"));
        let (Some(days), Some(hash)) = (days, hash) else {
            return Answer::empty(400);
        };
        relay((self.forward)(Call::Post {
            days,
            hash,
            locked: &request.body,
        }))
    }

    /// `DELETE /share/<id>`: the delete of a share (D349).
    fn share_delete(&self, id: &str, request: &Request) -> Answer {
        let Some(token) = request.header(&header("delete-token")) else {
            return Answer::empty(400);
        };
        if !ikarita_share::api::is_id(id) {
            return Answer::empty(404);
        }
        relay((self.forward)(Call::Delete { id, token }))
    }
}

/// The value of a lock, also after a panic of another holder.
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The name of a header of the API in lower case: `<name>-<words>`.
fn header(words: &str) -> String {
    format!("{}-{words}", ikarita_model::NAME)
}

/// The answer of the share service as the page gets it, or the reason
/// why there is none.
fn relay(result: Result<client::Answer, Failure>) -> Answer {
    match result {
        Ok(answer) => Answer {
            kind: "application/json",
            body: answer.body,
            ..Answer::empty(answer.status)
        },
        Err(Failure::Timeout) => error(504, "timeout", "The share service did not answer."),
        Err(Failure::Network(reason)) => error(502, "network", &reason),
    }
}
