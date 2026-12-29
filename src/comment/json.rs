//! The JSON of `comment --json` (37a): the same facts as the text, for a program that makes its own text.

use ikarita_core::{Difference, Known, PartState, TouchedPart, Url, Used, WayUse};
use ikarita_model::{RouteGap, StableName};
use serde_json::{Value, json};

use super::Facts;
use crate::unread_json::unread_words;

/// The facts, with the text of the comment: null when the change touches no
/// part of the map.
#[must_use]
pub fn comment_json(facts: &Facts, base: &str, text: Option<&str>) -> Value {
    let touched = facts.touched;
    let with_methods = |all: &[(Url, Vec<String>)]| -> Vec<Value> {
        let all = all.iter();
        all.map(|(url, methods)| json!({ "app": url.app, "path": url.path, "methods": methods }))
            .collect()
    };
    let gaps: Vec<Value> = touched
        .gaps
        .iter()
        .map(|gap| match gap {
            RouteGap::Libraries(names) => json!({ "kind": "libraries", "names": names }),
            RouteGap::Call => json!({ "kind": "call" }),
        })
        .collect();
    json!({
        "base": base,
        "commit": facts.commit,
        "uncommitted": facts.uncommitted,
        "text": text,
        "parts": touched.parts.iter().map(part).collect::<Vec<_>>(),
        "urls": {
            "known": match touched.known {
                Known::Follows => "yes",
                Known::No(_) => "no",
                Known::NoUrl => "none-found",
            },
            "runChangedCode": touched.runs,
            "total": touched.total,
            "check": urls(&touched.urls),
            "otherUsers": urls(&touched.others),
            "perhaps": urls(&touched.perhaps),
            "new": with_methods(&touched.new),
            "noLongerFound": with_methods(&touched.lost),
        },
        "different": touched.differences.iter().map(difference).collect::<Vec<_>>(),
        "map": {
            "link": facts.link.map(|link| &link.url),
            "expires": facts.link.map(|link| &link.expires),
            "command": text.map(|_| facts.command),
        },
        "notRead": gaps,
        "unread": {
            "before": unread_words(&touched.unread_before),
            "after": unread_words(&touched.unread_after),
        },
    })
}

fn url(own: &Url) -> Value {
    json!({ "app": own.app, "path": own.path })
}

fn urls(all: &[Url]) -> Vec<Value> {
    all.iter().map(url).collect()
}

fn part(own: &TouchedPart) -> Value {
    json!({
        "part": own.part.as_ref().map(StableName::as_str),
        "path": own.path,
        "change": match own.state {
            PartState::New => "new",
            PartState::Changed => "changed",
            PartState::Removed => "removed",
        },
        "description": own.description,
        "listsUrls": own.lists,
        "urls": own.urls.iter().map(url).collect::<Vec<_>>(),
    })
}

fn difference(own: &Difference) -> Value {
    let uses = |all: &[Used]| all.iter().filter_map(a_use).collect::<Vec<_>>();
    json!({ "urls": own.labels, "new": uses(&own.new), "noLonger": uses(&own.no_longer) })
}

fn a_use(own: &Used) -> Option<Value> {
    let (kind, name) = match &own.what {
        WayUse::Reads(name) => ("reads", name.as_str()),
        WayUse::Writes(name) => ("writes", name.as_str()),
        WayUse::Calls(name) => ("calls", name.as_str()),
        WayUse::Shows(name) => ("shows", name.as_str()),
        WayUse::Open => ("open", ""),
        WayUse::Asks(_) | WayUse::Through(..) | WayUse::Gap(..) => return None,
    };
    Some(json!({ "kind": kind, "name": name, "sure": own.sure }))
}
