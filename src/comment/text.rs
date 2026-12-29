//! The Markdown of the comment, in its order (D1040): the first sentence, the changed parts, what is different, the URLs to check, and where it comes from.

use ikarita_core::{Known, PartState, Touched, TouchedPart, Url};
use ikarita_model::{NAME, RouteGap, Unread};

use super::different::differences;
use super::escape::At::Line;
use super::escape::code;
use super::lists::{ROWS, closed, count, split};
use super::table::table;
use super::{Facts, Form};
use crate::unread_json::unread_words;

/// GitHub refuses a comment with more than 65 536 characters.
const LONGEST: usize = 60_000;

/// The hidden first line. The CI job finds its own comment by it, also one of
/// an older version, so these words never change (37b).
#[must_use]
pub fn mark() -> String {
    format!("<!-- {NAME}: this comment is updated at each push -->")
}

/// True when the change touches a part of the map: else there is no comment.
#[must_use]
pub fn has_text(touched: &Touched) -> bool {
    !(touched.parts.is_empty() && touched.new.is_empty() && touched.lost.is_empty())
}

/// The text of the comment; none when the change touches no part of the map.
#[must_use]
pub fn markdown(facts: &Facts, form: Form) -> Option<String> {
    if !has_text(facts.touched) {
        return None;
    }
    let text = whole(facts, form);
    if text.len() <= LONGEST {
        return Some(text);
    }
    Some(whole(facts, Form { short: true }))
}

fn whole(facts: &Facts, form: Form) -> String {
    let mut lines = vec![mark(), format!("**{}**", first_sentence(facts.touched))];
    if let Some(link) = facts.link {
        let day = day(&link.expires);
        let line = format!(
            "[See this change on the map]({}). The link works until {day}.",
            link.url
        );
        lines.extend([String::new(), line]);
    }
    for note in notes(facts.touched) {
        lines.extend([String::new(), note]);
    }
    lines.extend(table(facts, form));
    lines.extend(differences(facts, form));
    lines.extend(to_check(facts, form));
    if facts.link.is_none() {
        let line = format!(
            "To see this change on the map, run `{}` in this branch.",
            facts.command
        );
        lines.extend([String::new(), line]);
    }
    lines.extend([String::new(), last_line(facts)]);
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

/// `5 January 2027` for the time `2027-01-05T08:15:42Z`, in UTC.
fn day(time: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let date = time.get(..10).unwrap_or(time);
    let mut words = date.split('-');
    let (year, month, day) = (words.next(), words.next(), words.next());
    let number = |text: Option<&str>| text.and_then(|text| text.parse::<usize>().ok());
    let name = number(month).and_then(|month| MONTHS.get(month.checked_sub(1)?));
    match (year, name, number(day)) {
        (Some(year), Some(name), Some(day)) => format!("{day} {name} {year}"),
        _ => date.to_owned(),
    }
}

/// `4 parts changed. 50 of 158 URLs use them.`: a fact, and no alarm.
fn first_sentence(touched: &Touched) -> String {
    let parts = touched.parts.len();
    let start = format!("{} changed.", count(parts, "part", "parts"));
    let (it, they) = if parts == 1 {
        ("it", "It only lists")
    } else {
        ("them", "They only list")
    };
    let of = |number: usize, one: &str, many: &str| {
        let verb = if number == 1 { one } else { many };
        let urls = count(touched.total, "URL", "URLs");
        format!("{number} of {urls} {verb}")
    };
    let used = touched.urls.len();
    let end = match &touched.known {
        _ if used > 0 && touched.runs => format!("{} the changed code.", of(used, "runs", "run")),
        _ if used > 0 => {
            let least = if touched.gaps.is_empty() {
                ""
            } else {
                "At least "
            };
            format!("{least}{} {it}.", of(used, "uses", "use"))
        }
        _ if !touched.perhaps.is_empty() => {
            let used = of(touched.perhaps.len(), "uses", "use");
            format!("Perhaps {used} {it}.")
        }
        _ if parts > 0 && touched.parts.iter().all(|part| part.lists) => format!("{they} URLs."),
        Known::Follows if touched.unread_after.is_empty() => format!("No URL uses {it}."),
        Known::Follows | Known::No(_) => format!("{NAME} does not know which URLs use {it}."),
        Known::NoUrl => format!("{NAME} found no URL in this app."),
    };
    format!("{start} {end}")
}

/// What the map does not know about the numbers.
fn notes(touched: &Touched) -> Vec<String> {
    let mut found: Vec<String> = touched
        .gaps
        .iter()
        .map(|gap| match gap {
            RouteGap::Libraries(names) => {
                let names: Vec<String> = names.iter().map(|name| code(name, Line)).collect();
                let names = names.join(" and ");
                format!("{NAME} does not read the routes of {names} yet: many URLs can be missing.")
            }
            RouteGap::Call => {
                format!("{NAME} does not know a route call of this app: URLs can be missing.")
            }
        })
        .collect();
    match &touched.known {
        Known::No(gaps) if gaps.is_empty() => {
            found.push(format!(
                "{NAME} does not read the URLs of this framework yet."
            ));
        }
        Known::NoUrl if touched.parts.iter().all(|part| part.urls.is_empty()) => {
            found.push(format!(
                "If this app has URLs, {NAME} does not know their framework yet."
            ));
        }
        _ => {}
    }
    let unread = |files: &[Unread], when: &str| {
        let words = unread_words(files)?;
        let (path, more) = words.split_once(" and ").unwrap_or((&words, ""));
        let more = if more.is_empty() {
            String::new()
        } else {
            format!(" and {more}")
        };
        Some(format!("{}{more} {when} this change", code(path, Line)))
    };
    let files: Vec<String> = [
        unread(&touched.unread_before, "before"),
        unread(&touched.unread_after, "after"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !files.is_empty() {
        let files = files.join(", and ");
        found.push(format!(
            "{NAME} could not read {files}. So it does not know all URLs."
        ));
    }
    found
}

/// A URL as code, with its App when the comment has more than one.
pub(super) fn named(facts: &Facts, url: &Url) -> String {
    let app = facts
        .app_of(url)
        .map(|app| format!(" in {}", code(app, Line)));
    format!("{}{}", code(&url.path, Line), app.unwrap_or_default())
}

/// The URLs to check, and the other ones in closed lists.
fn to_check(facts: &Facts, form: Form) -> Vec<String> {
    let touched = facts.touched;
    let is_new = |url: &Url| touched.new.iter().any(|(own, _)| own == url);
    let all: Vec<&Url> = touched.urls.iter().filter(|url| !is_new(url)).collect();
    let strong = touched.urls[..touched.first]
        .iter()
        .filter(|url| !is_new(url))
        .count();
    let names = |urls: &[&Url]| {
        let names: Vec<String> = urls.iter().map(|url| named(facts, url)).collect();
        vec![names.join(" · ")]
    };
    let mut lines = Vec::new();
    let (open, rest) = split(&all, ROWS);
    if !open.is_empty() {
        let is_code = strong >= open.len();
        let reason = if is_code {
            " They run the changed code."
        } else if !rest.is_empty() && touched.ranked {
            " They use the most changed files."
        } else {
            ""
        };
        let first = if rest.is_empty() || reason.is_empty() {
            ""
        } else {
            " first"
        };
        let title = match open.len() {
            1 => "**Check this URL.**".to_owned(),
            _ => format!("**Check these URLs{first}.**{reason}"),
        };
        lines.extend([String::new(), title, String::new()]);
        lines.extend(open.iter().map(|url| format!("- {}", named(facts, url))));
        // The order of the check is only for the open ones.
        let mut rest = rest.to_vec();
        rest.sort_by_key(|url| (&url.path, &url.app));
        let words = count(rest.len(), "more URL", "more URLs");
        lines.extend(closed(&words, &rest, form, names));
    }
    let others: Vec<&Url> = touched.others.iter().filter(|url| !is_new(url)).collect();
    let words = format!(
        "{} a changed file; {NAME} found no changed function in {}",
        count(others.len(), "other URL uses", "other URLs use"),
        if others.len() == 1 { "it" } else { "them" },
    );
    lines.extend(closed(&words, &others, form, names));
    let perhaps: Vec<&Url> = touched.perhaps.iter().collect();
    let more = if touched.urls.is_empty() { "" } else { " more" };
    let words = format!(
        "Perhaps {}{more}: the code does not say it for sure",
        perhaps.len()
    );
    lines.extend(closed(&words, &perhaps, form, names));
    lines
}

/// The small last line: who says it, and what it can miss.
fn last_line(facts: &Facts) -> String {
    let parts = facts
        .touched
        .parts
        .iter()
        .filter(|part| part.state != PartState::Removed);
    let parts: Vec<&TouchedPart> = parts.collect();
    let bare = parts
        .iter()
        .filter(|part| part.description.is_none())
        .count();
    let mut found = Vec::new();
    if facts.describes && bare > 0 {
        let have = if bare == 1 { "has" } else { "have" };
        found.push(match parts.len() {
            1 => "This part has no description.".to_owned(),
            all => format!("{bare} of {all} changed parts {have} no description."),
        });
    }
    let commit: String = facts.commit.chars().take(7).collect();
    let more = if facts.uncommitted {
        " and the changes that are not committed"
    } else {
        ""
    };
    found.push(format!(
        "[{NAME}](https://{NAME}.dev) read the code of {commit}{more}, with no LLM."
    ));
    if !facts.touched.urls.is_empty() {
        found.push("A list can miss a URL.".to_owned());
    }
    format!("<sub>{}</sub>", found.join(" "))
}
