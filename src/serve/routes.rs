//! The routes of the local server and its safety rules (23b, D348): the
//! `Host`, the key, the `Origin`, `OPTIONS`, no path from the request.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{Value, json};

use super::describe::{BODY as DESCRIPTION_BODY, Editor, files_of};
use super::http::{Answer, Request};
use super::top::top_of_file;
use crate::description_file::Homes;
use crate::settings::{self, Template};
use crate::sharing::client::{self, Failure};
use crate::snapshot::Descriptions;

/// The most bytes of the body of `POST /template` (23b, rule 4).
pub const TEMPLATE_BODY: usize = 4 * 1024;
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

/// The page made again from the description files of now, with the value
/// `descriptions` of its data; `None` when it cannot be made: then the old
/// page stays.
pub type Remake<'a> =
    Box<dyn Fn(&Descriptions) -> Option<(String, Descriptions)> + Send + Sync + 'a>;

/// What the server serves.
pub struct Site<'a> {
    pub port: u16,
    /// The key of the page: 64 hexadecimal digits.
    pub key: String,
    /// The page, with the template of the last Save in its data.
    pub page: Mutex<String>,
    /// The value `descriptions` of the snapshot in the page.
    pub descriptions: Mutex<Descriptions>,
    /// The content policy of the page.
    pub policy: String,
    /// The script and the style of the template view (D391).
    pub view: (String, String),
    /// The root of the repository.
    pub root: PathBuf,
    /// The file of each part of the snapshot that has one: the only
    /// paths that `GET /top/` reads.
    pub files: HashMap<String, String>,
    pub forward: Forward,
    /// Save and Commit of a description (29c).
    pub editor: Editor,
    /// The map of the page, for the names of its parts.
    pub map: ikarita_model::Map,
    pub remake: Remake<'a>,
}

/// The most bytes of the body of a request to the path.
#[must_use]
pub fn body_limit(method: &str, path: &str) -> usize {
    match (method, path) {
        ("POST", "/template") => TEMPLATE_BODY,
        ("POST", "/description" | "/commit") => DESCRIPTION_BODY,
        ("POST", "/share") => SHARE_BODY,
        _ => 0,
    }
}

/// True when the two texts are equal, in a time that does not depend on
/// where they differ.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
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
        if request.method == "GET" && (request.path == "/" || request.path.starts_with("/?")) {
            self.refresh();
            return Answer {
                status: 200,
                kind: "text/html; charset=utf-8",
                body: lock(&self.page).clone().into_bytes(),
                policy: self.policy.clone(),
            };
        }
        // The template view holds no data: no key (D391).
        let view = match request.path.as_str() {
            ikarita_view::template::SCRIPT_PATH => {
                Some(("text/javascript; charset=utf-8", &self.view.0))
            }
            ikarita_view::template::STYLE_PATH => Some(("text/css; charset=utf-8", &self.view.1)),
            _ => None,
        };
        if let (Some((kind, text)), "GET") = (view, request.method.as_str()) {
            return Answer {
                status: 200,
                kind,
                body: text.clone().into_bytes(),
                policy: "default-src 'none'".to_owned(),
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
        let path = request.path.as_str();
        match (request.method.as_str(), path) {
            ("GET", _) if path.starts_with("/top/") => self.top(&path["/top/".len()..]),
            ("POST", "/template") => self.template(&request.body),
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
            ("POST", "/share") => self.share_post(request),
            ("DELETE", _) if path.starts_with("/share/") => {
                self.share_delete(&path["/share/".len()..], request)
            }
            _ => Answer::empty(404),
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
        let mut words = lock(&self.descriptions);
        if words
            .files
            .as_ref()
            .is_none_or(|files| *files == files_of(&self.root, &self.map))
        {
            return;
        }
        if let Some((page, new)) = (self.remake)(&words) {
            *lock(&self.page) = page;
            *words = new;
        }
    }

    /// `GET /top/<stable name>`: the top of the file of a part of the
    /// snapshot (D350). A name that the snapshot does not have gives 404.
    fn top(&self, name: &str) -> Answer {
        let Some(path) = decoded(name).and_then(|name| self.files.get(&name)) else {
            return Answer::empty(404);
        };
        let top = top_of_file(&self.root, path);
        Answer::json(
            200,
            &json!({ "path": path, "lines": top.lines, "import": top.import,
                "above": top.above, "from": top.from, "form": top.form }),
        )
    }

    /// `POST /template`: writes `<name>.toml` with the same rules as the
    /// command (23b, rule 6).
    fn template(&self, body: &[u8]) -> Answer {
        let value: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        let template = value["template"].as_str().and_then(Template::of);
        let custom = value["custom"].as_str();
        let Some(template) = template else {
            return error(
                400,
                "usage",
                "The template must be doc, plain, custom or file.",
            );
        };
        let custom = if template == Template::Custom {
            custom
        } else {
            None
        };
        match settings::write(&self.root, template, custom) {
            Ok(changed) => {
                self.saved(template, custom);
                Answer::json(
                    200,
                    &json!({
                        "template": template.name(),
                        "file": crate::messages::settings_file(),
                        "changed": changed,
                    }),
                )
            }
            Err(failed) => error(400, failed.code, &failed.message),
        }
    }

    /// After a Save, the page holds the new template, so a reload of the
    /// tab shows it. Only the data block changes, which the content policy
    /// does not hash.
    fn saved(&self, template: Template, custom: Option<&str>) {
        let mut words = lock(&self.descriptions);
        let old = data_text(&words);
        words.template = Some(template);
        words.custom = custom.map(str::to_owned);
        let new = data_text(&words);
        let mut page = lock(&self.page);
        *page = page.replacen(&old, &new, 1);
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

/// The key and the value `descriptions` as the data block of the page
/// holds them (each `<` as `\u003c`, 12a).
fn data_text(words: &Descriptions) -> String {
    let json = serde_json::to_string(words).unwrap_or_default();
    format!("\"descriptions\":{}", json.replace('<', "\\u003c"))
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
            status: answer.status,
            kind: "application/json",
            body: answer.body,
            policy: "default-src 'none'".to_owned(),
        },
        Err(Failure::Timeout) => error(504, "timeout", "The share service did not answer."),
        Err(Failure::Network(reason)) => error(502, "network", &reason),
    }
}

/// The text of a percent-encoded path piece, when it is UTF-8.
#[must_use]
pub fn decoded(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = std::str::from_utf8(bytes.get(at + 1..at + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}
