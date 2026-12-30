//! A regular expression as the path of a route: a person sees no sign of the
//! expression (33m).

use ikarita_model::HOLE;

/// The path of a regular expression: `<id>` for a group with the name `id`,
/// `*` for `.*` after a `/` at its end, and `…` for each other part that is
/// not one fixed text.
pub(super) fn clean(rule: &str) -> String {
    let mut reader = Rule {
        rest: rule,
        is_whole: true,
        left: DEPTH,
    };
    let mut path = reader.many();
    if !reader.rest.is_empty() {
        // A `)` with no `(`: what follows is not known.
        add(&mut path, &HOLE.to_string());
    }
    path
}

/// Adds a text, with one `…` where two meet.
fn add(path: &mut String, after: &str) {
    let after = after
        .strip_prefix(HOLE)
        .filter(|_| path.ends_with(HOLE))
        .unwrap_or(after);
    path.push_str(after);
}

/// The most groups inside each other that the reader opens.
const DEPTH: usize = 20;

struct Rule<'a> {
    rest: &'a str,
    /// False inside a group: its end is not the end of the path.
    is_whole: bool,
    left: usize,
}

/// How often a part is there.
enum Count {
    One,
    /// `?`
    Perhaps,
    Other,
}

impl Rule<'_> {
    fn next(&mut self) -> Option<char> {
        let sign = self.rest.chars().next()?;
        self.rest = &self.rest[sign.len_utf8()..];
        Some(sign)
    }

    /// The path up to the end, or up to the `)` of the group.
    fn many(&mut self) -> String {
        let mut path = String::new();
        let mut is_choice = false;
        while !self.rest.is_empty() && !self.rest.starts_with(')') {
            let part = self.part(&path);
            is_choice |= part.is_none();
            add(&mut path, &part.unwrap_or_default());
        }
        if is_choice { HOLE.to_string() } else { path }
    }

    /// The path of the next part; none for `|`.
    fn part(&mut self, before: &str) -> Option<String> {
        let hole = || HOLE.to_string();
        let sign = self.next()?;
        let part = match sign {
            '|' => return None,
            '^' | '$' => return Some(String::new()),
            '.' | '[' => {
                if sign == '[' {
                    self.class();
                }
                let is_rest = sign == '.' && matches!(self.rest, "*" | "*$" | "*\\Z");
                if is_rest && self.is_whole && (before.is_empty() || before.ends_with('/')) {
                    self.rest = "";
                    return Some("*".to_owned());
                }
                hole()
            }
            '(' => self.group(),
            '\\' => match self.next() {
                Some('A' | 'Z' | 'b' | 'B') => return Some(String::new()),
                Some(sign) if !sign.is_alphanumeric() => sign.to_string(),
                _ => hole(),
            },
            _ => sign.to_string(),
        };
        Some(match self.count() {
            Count::One => part,
            // `/?` at the end is the same address for a person.
            Count::Perhaps if part == "/" && self.is_whole => {
                let is_end = matches!(self.rest, "" | "$" | "\\Z");
                if is_end { String::new() } else { part }
            }
            // One segment or more signs of it: the name says it.
            Count::Other if part.starts_with('<') => part,
            Count::Perhaps | Count::Other => hole(),
        })
    }

    /// The path of a group, after its `(`.
    fn group(&mut self) -> String {
        let name = self.rest.strip_prefix("?P<").and_then(|inner| {
            let (name, rest) = inner.split_once('>')?;
            self.rest = rest;
            Some(format!("<{name}>"))
        });
        let mut is_text = true;
        if name.is_none() && self.next_is('?') {
            // `(?:…)` has a text; `(?=…)`, `(?i)` and the others have none.
            is_text = self.next_is(':');
        }
        let Some(left) = self.left.checked_sub(1) else {
            self.rest = "";
            return HOLE.to_string();
        };
        let is_whole = std::mem::take(&mut self.is_whole);
        self.left = left;
        let inner = self.many();
        (self.is_whole, self.left) = (is_whole, left + 1);
        if !self.next_is(')') {
            return HOLE.to_string();
        }
        name.unwrap_or(if is_text { inner } else { HOLE.to_string() })
    }

    fn next_is(&mut self, sign: char) -> bool {
        let after = self.rest.strip_prefix(sign);
        self.rest = after.unwrap_or(self.rest);
        after.is_some()
    }

    /// Goes to the end of `[…]`, after its `[`.
    fn class(&mut self) {
        self.next_is('^');
        // A `]` at the start is a sign of the class.
        self.next_is(']');
        while let Some(sign) = self.next() {
            match sign {
                '\\' => {
                    self.next();
                }
                ']' => return,
                _ => {}
            }
        }
    }

    fn count(&mut self) -> Count {
        let mut count = Count::One;
        loop {
            let end = match self.rest.chars().next() {
                Some('?' | '*' | '+') => 1,
                Some('{') => match self.rest.find('}') {
                    Some(end) => end + 1,
                    None => return count,
                },
                _ => return count,
            };
            let is_first = matches!(count, Count::One);
            count = if is_first && self.rest.starts_with('?') {
                Count::Perhaps
            } else {
                Count::Other
            };
            self.rest = &self.rest[end..];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn a_rule_becomes_a_path() {
        for (rule, path) in [
            ("^orders/(?P<id>[0-9]+)/$", "orders/<id>/"),
            (r"^(?P<a>(x|[)]\))+)-(?P<b>\w+)\Z", "<a>-<b>"),
            (r"^\.well\-known/([^/]*)$", ".well-known/…"),
            ("^$", ""),
            (r"^images/([^/]*)/(\d*)/([^/]*)/[^/]*$", "images/…/…/…/…"),
            (r"^orders/\d+/lines/$", "orders/…/lines/"),
            (r"^orders/[0-9]{4}-\d{2}/$", "orders/…-…/"),
        ] {
            assert_eq!(clean(rule), path, "{rule}");
        }
    }

    #[test]
    fn a_part_that_is_perhaps_there_is_not_known() {
        for (rule, path) in [
            (r"^logo(?:/(?P<filename>.+))?/?$", "logo…"),
            (r"^share/(?P<slug>\w+)/?$", "share/<slug>"),
            ("^a/?b$", "a/b"),
            ("^notes?/$", "note…/"),
            ("^(?:in|out)/$", "…/"),
            ("^in/$|^out/$", "…"),
            ("^(?:in)/$", "in/"),
            ("^(?i)in/$", "…in/"),
        ] {
            assert_eq!(clean(rule), path, "{rule}");
        }
    }

    #[test]
    fn each_address_below_a_start() {
        for (rule, path) in [
            (".*", "*"),
            ("^api/.*$", "api/*"),
            ("^api.*", "api…"),
            ("^(.*)/end$", "…/end"),
            ("^static/(?P<path>.*)$", "static/<path>"),
        ] {
            assert_eq!(clean(rule), path, "{rule}");
        }
    }

    #[test]
    fn a_rule_that_does_not_end_is_not_known() {
        for (rule, path) in [
            ("a/(?P<open", "a/…"),
            ("a/(b", "a/…"),
            ("a/[b", "a/…"),
            ("a)b", "a…"),
            ("a/\\", "a/…"),
        ] {
            assert_eq!(clean(rule), path, "{rule}");
        }
        assert_eq!(clean(&"(a".repeat(100_000)), "…");
    }
}
