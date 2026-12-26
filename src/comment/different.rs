//! The new and the lost URLs, and what a URL does now that it did not do before (36b), in the words of the comment.

use ikarita_core::{Difference, Url, Used, WayUse};
use ikarita_model::NAME;

use super::escape::At::Line;
use super::escape::{code, words};
use super::lists::{LINES, closed, count, split};
use super::text::named;
use super::{Facts, Form};

/// The most characters of the name of a method.
const METHOD: usize = 40;

/// The new and the lost URLs, then what a URL does now.
pub(super) fn differences(facts: &Facts, form: Form) -> Vec<String> {
    let touched = facts.touched;
    let with_methods = |start: String| {
        move |(url, methods): &(Url, Vec<String>)| {
            let methods = if methods.is_empty() {
                String::new()
            } else {
                let methods: Vec<String> =
                    methods.iter().map(|own| words(own, METHOD, Line)).collect();
                format!(" ({})", methods.join(", "))
            };
            format!("- {start} {}{methods}", named(facts, url))
        }
    };
    let new: Vec<String> = touched
        .new
        .iter()
        .map(with_methods("New URL:".to_owned()))
        .collect();
    let lost = touched
        .lost
        .iter()
        .map(with_methods(format!("{NAME} no longer finds")));
    let lost: Vec<String> = lost.collect();
    let now: Vec<String> = touched.differences.iter().map(difference).collect();
    let (mut open, mut rest) = (Vec::new(), Vec::new());
    let more = [
        (
            &new,
            count(
                new.len().saturating_sub(LINES),
                "more new URL",
                "more new URLs",
            ),
        ),
        (
            &lost,
            format!(
                "{} that {NAME} no longer finds",
                count(lost.len().saturating_sub(LINES), "more URL", "more URLs")
            ),
        ),
        (
            &now,
            count(
                now.len().saturating_sub(LINES),
                "more difference",
                "more differences",
            ),
        ),
    ];
    for (all, words) in more {
        let (first, others) = split(all, LINES);
        open.extend(first.iter().cloned());
        rest.extend(closed(&words, others, form, <[String]>::to_vec));
    }
    if open.is_empty() {
        return Vec::new();
    }
    open.insert(0, String::new());
    open.extend(rest);
    open
}

/// `` - `POST /loans`: it can now write `notices`. ``
fn difference(own: &Difference) -> String {
    let first = own
        .labels
        .first()
        .map(|label| code(label, Line))
        .unwrap_or_default();
    let others = match own.labels.len() {
        0 | 1 => String::new(),
        number => format!(" and {}", count(number - 1, "more URL", "more URLs")),
    };
    let it = if own.labels.len() > 1 { "they" } else { "it" };
    let mut found: Vec<String> = uses(&own.new, true);
    found.extend(uses(&own.no_longer, false));
    let found: Vec<String> = found
        .iter()
        .map(|words| words.replace("{it}", it))
        .collect();
    format!("- {first}{others}: {}.", found.join("; "))
}

/// One text for each kind of use, in the words of the page (36b).
fn uses(all: &[Used], is_new: bool) -> Vec<String> {
    let mut groups: Vec<((&str, bool), Vec<String>)> = Vec::new();
    for own in all {
        let (word, name) = match &own.what {
            WayUse::Reads(name) => ("read", name.as_str()),
            WayUse::Writes(name) => ("write", name.as_str()),
            WayUse::Calls(name) => ("call", own.label.as_deref().unwrap_or(name.as_str())),
            WayUse::Shows(name) => ("show", name.as_str()),
            WayUse::Open => ("ask", ""),
            // The comparison gives none of them.
            WayUse::Asks(_) | WayUse::Through(..) | WayUse::Gap(..) => continue,
        };
        let name = if name.is_empty() {
            "a table that the map cannot name".to_owned()
        } else {
            code(name, Line)
        };
        let key = (word, own.sure);
        match groups.iter_mut().find(|(own, _)| *own == key) {
            Some((_, names)) => names.push(name),
            None => groups.push((key, vec![name])),
        }
    }
    let text = |((word, sure), names): ((&str, bool), Vec<String>)| {
        let (first, others) = split(&names, LINES);
        let more = match others.len() {
            0 => String::new(),
            number => format!(" and {number} more"),
        };
        let perhaps = if sure { "" } else { "perhaps " };
        let verb = if is_new { "can now" } else { "can no longer" };
        format!("{perhaps}{{it}} {verb} {word} {}{more}", first.join(", "))
    };
    groups.into_iter().map(text).collect()
}
