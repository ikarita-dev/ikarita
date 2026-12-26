//! The position text that `open` and `share` take (10a, "The position
//! text"; 12f, "The text"): the strict check of its steps 1 to 4, and its
//! canonical text, which becomes `start` of the snapshot (14a).

use crate::errors::ErrorMessage;
use crate::messages::bad_position;

/// The views of the page (12c).
const VIEWS: [&str; 3] = ["structure", "change", "impact"];

/// A position that passed the steps 1 to 3: each key at most one time,
/// each value decoded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Position {
    /// The text as the person gave it, for the message of an error.
    text: String,
    pub view: Option<String>,
    pub open: Option<String>,
    pub sel: Option<String>,
    /// The commit whose places the change view marks (36a): only the page of
    /// the local server has the commits.
    pub commit: Option<String>,
    /// The label of an address that the page follows (35a).
    pub follow: Option<String>,
}

impl Position {
    /// Checks the text with the steps 1 to 3 (10a).
    ///
    /// # Errors
    ///
    /// `bad-position` with the reason of the first step that fails.
    pub fn parse(text: &str) -> Result<Position, ErrorMessage> {
        let bad = |reason: String| bad_position(text, &reason);
        let mut position = Position {
            text: text.to_owned(),
            ..Position::default()
        };
        let body = text.strip_prefix('#').unwrap_or(text);
        if body.is_empty() {
            return Ok(position);
        }
        for item in body.split('&') {
            let Some((key, value)) = item.split_once('=') else {
                return Err(bad(format!("the item '{item}' has no '='")));
            };
            let slot = match key {
                "view" => &mut position.view,
                "open" => &mut position.open,
                "sel" => &mut position.sel,
                "commit" => &mut position.commit,
                "follow" => &mut position.follow,
                _ => {
                    return Err(bad(format!(
                        "'{key}' is not a key of a position (view, open, sel, commit, follow)"
                    )));
                }
            };
            if slot.is_some() {
                return Err(bad(format!("the key '{key}' is two times")));
            }
            let decoded = decode(value)
                .ok_or_else(|| bad(format!("the value of {key} is not valid UTF-8")))?;
            *slot = Some(decoded);
        }
        if let Some(view) = &position.view
            && !VIEWS.contains(&view.as_str())
        {
            return Err(bad(format!(
                "'{view}' is not a view (structure, change, impact)"
            )));
        }
        // An address can be followed inside one change (36b).
        let in_view = position
            .view
            .as_deref()
            .is_some_and(|view| view != "change");
        if position.follow.is_some() && (position.sel.is_some() || in_view) {
            return Err(bad(
                "'follow' cannot be together with 'sel', or with a view that is not 'change'"
                    .to_owned(),
            ));
        }
        if position.commit.is_some() && position.view.as_deref() != Some("change") {
            return Err(bad("'commit' needs 'view=change'".to_owned()));
        }
        Ok(position)
    }

    /// Step 4, after the map is made: the value of `open` (when not empty)
    /// and of `sel` must name a part of the map of now, or a part that the
    /// change data shows as removed. `known` says if a name is such a part,
    /// and `followed` if the map can follow an address.
    ///
    /// # Errors
    ///
    /// `bad-position`: `<name> is not a part of this map`, or `<label> is not
    /// an address that this map can follow`.
    pub fn check(
        &self,
        known: impl Fn(&str) -> bool,
        followed: impl Fn(&str) -> bool,
    ) -> Result<(), ErrorMessage> {
        if let Some(label) = self.follow.as_deref().filter(|label| !followed(label)) {
            return Err(bad_position(
                &self.text,
                &format!("{label} is not an address that this map can follow"),
            ));
        }
        let names = [
            self.open.as_deref().filter(|name| !name.is_empty()),
            self.sel.as_deref(),
        ];
        for name in names.into_iter().flatten() {
            if !known(name) {
                return Err(bad_position(
                    &self.text,
                    &format!("{name} is not a part of this map"),
                ));
            }
        }
        Ok(())
    }

    /// The position for a map that leaves the computer: it has no commits.
    #[must_use]
    pub fn leaving(&self) -> Position {
        Position {
            commit: None,
            ..self.clone()
        }
    }

    /// The canonical text (12f): the keys in the order `view`, `open`,
    /// `sel`, `commit`, `follow`, each value encoded, with each key that has its default left
    /// out. `home_open` is the open part of home (07b).
    #[must_use]
    pub fn canonical(&self, home_open: Option<&str>) -> String {
        let mut items = Vec::new();
        if let Some(view) = self.view.as_deref().filter(|view| *view != "structure") {
            items.push(format!("view={view}"));
        }
        if let Some(open) = &self.open {
            let default = match home_open {
                Some(home) => open == home,
                None => open.is_empty(),
            };
            if !default {
                items.push(format!("open={}", encode(open)));
            }
        }
        if let Some(sel) = &self.sel {
            items.push(format!("sel={}", encode(sel)));
        }
        if let Some(commit) = &self.commit {
            items.push(format!("commit={}", encode(commit)));
        }
        if let Some(follow) = &self.follow {
            items.push(format!("follow={}", encode(follow)));
        }
        items.join("&")
    }
}

/// Decodes each `%XX`; never `+` to a space. A `%` that is not followed by
/// two hexadecimal digits stays as it is. None when the bytes are not
/// valid UTF-8.
pub(crate) fn decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = |offset: usize| {
            bytes
                .get(at + offset)
                .and_then(|byte| (*byte as char).to_digit(16))
        };
        if bytes[at] == b'%'
            && let (Some(high), Some(low)) = (hex(1), hex(2))
        {
            // Two hexadecimal digits are at most 255.
            out.push(u8::try_from(high * 16 + low).unwrap_or(0));
            at += 3;
            continue;
        }
        out.push(bytes[at]);
        at += 1;
    }
    String::from_utf8(out).ok()
}

/// Encodes a value as the page writes it (12f): each byte that is not
/// `A`–`Z`, `a`–`z`, `0`–`9`, `-`, `.`, `_`, `~`, `:`, `/` or `@` as `%`
/// and two hexadecimal digits in capitals.
#[must_use]
pub fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~:/@".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests;
