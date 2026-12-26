//! The address that opens the map (23c, D1022). The page holds the key of
//! the server, and each account of the computer can ask `127.0.0.1`. So the
//! page is at an address with a secret. The program that opens the browser
//! gets another address, a ticket: other accounts can see the arguments of a
//! program, and a ticket works one time.

use std::io;
use std::sync::{Mutex, PoisonError};

use ikarita_model::NAME;

use super::http::Answer;
use super::new_key;
use super::routes::same;

/// The start of the path of the page.
const START: &str = "/map/";

/// The secret of the page and the ticket.
pub struct Door {
    secret: String,
    ticket: Mutex<Option<String>>,
}

/// What a path opens.
#[derive(Debug, PartialEq, Eq)]
pub enum Opens {
    /// The page.
    Page,
    /// The ticket, for the first time: the browser goes to this path.
    Next(String),
    /// Nothing: no secret, a wrong one, or a ticket that was used.
    Nothing,
    /// The path is not one of a page.
    Other,
}

impl Door {
    /// A new secret and a new ticket.
    ///
    /// # Errors
    ///
    /// The error of the system random source.
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            secret: new_key()?,
            ticket: Mutex::new(Some(new_key()?)),
        })
    }

    /// The path of the page.
    #[must_use]
    pub fn path(&self) -> String {
        format!("{START}{}", self.secret)
    }

    /// The path that opens the page one time; the one of the page after that.
    #[must_use]
    pub fn ticket_path(&self) -> String {
        let ticket = self.ticket.lock().unwrap_or_else(PoisonError::into_inner);
        ticket
            .as_ref()
            .map_or_else(|| self.path(), |ticket| format!("{START}{ticket}"))
    }

    /// What the path of a `GET` opens. It uses the ticket.
    #[must_use]
    pub fn opens(&self, path: &str) -> Opens {
        let path = path.split('?').next().unwrap_or_default();
        let Some(given) = path.strip_prefix(START) else {
            return if path == "/" {
                Opens::Nothing
            } else {
                Opens::Other
            };
        };
        if same(given, &self.secret) {
            return Opens::Page;
        }
        let mut ticket = self.ticket.lock().unwrap_or_else(PoisonError::into_inner);
        match ticket.take_if(|ticket| same(given, ticket)) {
            Some(_) => Opens::Next(self.path()),
            None => Opens::Nothing,
        }
    }
}

/// The page for an address that opens nothing. It holds no data, not even a
/// name.
#[must_use]
pub fn closed() -> Answer {
    Answer {
        kind: "text/html; charset=utf-8",
        body: format!(
            "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{NAME}</title><h1>This address does not open a map</h1><p>It is from an older map, or a part of it is missing. Use the page that opened last, or run <code>{NAME} open</code> again.</p></html>\n"
        )
        .into_bytes(),
        ..Answer::empty(403)
    }
}

#[cfg(test)]
mod tests {
    use super::{Door, Opens};

    #[test]
    fn only_the_secret_and_the_first_use_of_the_ticket_open_the_page() {
        let door = Door::new().expect("random bytes");
        let (page, ticket) = (door.path(), door.ticket_path());
        assert_ne!(page, ticket);
        for path in ["/", "/?a", "/map/", "/map/a", &page[..page.len() - 1]] {
            assert_eq!(door.opens(path), Opens::Nothing, "{path}");
        }
        assert_eq!(door.opens("/reasons"), Opens::Other);
        assert_eq!(door.opens(&page), Opens::Page);
        assert_eq!(door.opens(&ticket), Opens::Next(page.clone()));
        assert_eq!(door.opens(&ticket), Opens::Nothing);
        assert_eq!(door.opens(&page), Opens::Page);
        assert_eq!(door.ticket_path(), page);
    }
}
