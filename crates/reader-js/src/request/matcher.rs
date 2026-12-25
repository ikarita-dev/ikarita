//! The routes that the code before the routes runs for: the patterns of its `matcher`, against each page and each route of the App.

use std::collections::BTreeSet;

use ikarita_model::{
    FactKind, Facts, Interface, Place, ReaderError, StableName, UsesFact, UsesTarget,
};

use super::part;
use crate::kinds::{JS_FILE, JS_FOLDER};
use crate::parse::JsFile;
use crate::paths::{at_or_below, folder_of};

/// Whether a pattern of a matcher takes a path; `None` for a pattern that
/// this reader does not know. The holes of a route are any word.
fn takes(pattern: &str, route: &str) -> Option<bool> {
    if let Some(rest) = pattern.strip_prefix("/((?!") {
        // `/((?!api|_next/static).*)`: each path that does not start so.
        let (words, end) = rest.rsplit_once(')').and_then(|(own, end)| {
            let own = own.strip_suffix(".*").or_else(|| own.strip_suffix(".+"))?;
            Some((own.strip_suffix(')')?, end))
        })?;
        if !end.is_empty() || words.contains(['(', ')', '[', '*', '+', '?']) {
            return None;
        }
        let path = route.trim_start_matches('/');
        return Some(!words.split('|').any(|word| {
            let word = word.replace("\\.", ".");
            word.strip_suffix('$')
                .map_or(path.starts_with(&word), |word| path == word)
        }));
    }
    let route: Vec<&str> = route.split('/').filter(|own| !own.is_empty()).collect();
    let mut at = 0;
    for own in pattern.split('/').filter(|own| !own.is_empty()) {
        let is_all = own == "(.*)" || own == ":path(.*)";
        if is_all || (own.starts_with(':') && own.ends_with('*')) {
            return Some(true);
        }
        if own.starts_with(':') && own.ends_with('+') {
            return Some(route.len() > at);
        }
        if own.contains(['(', ')', '?', '*', '+', '|']) {
            return None;
        }
        let Some(segment) = route.get(at) else {
            return Some(false);
        };
        if !own.starts_with(':') && own != *segment {
            return Some(false);
        }
        at += 1;
    }
    Some(at == route.len())
}

/// Whether the code runs for a path; false for a pattern that this reader
/// does not know. `None`: it does not run for it.
pub(super) fn runs_for(file: &JsFile, path: &str) -> Option<bool> {
    let Some(matcher) = &file.matcher else {
        return Some(true);
    };
    let mut all = matcher.patterns.iter().map(|own| takes(own, path));
    if all.clone().any(|own| own == Some(true)) {
        return Some(true);
    }
    all.any(|own| own.is_none()).then_some(false)
}

/// Adds the relations of the file that runs before the routes: to the folder
/// of the routes when it runs for each one, else to the largest folders and
/// the files that it runs for.
pub(super) fn add(
    path: &str,
    file: &JsFile,
    roots: &[String],
    facts: &mut Facts,
) -> Result<(), ReaderError> {
    let from = part(&JS_FILE, path)?;
    let place = file
        .matcher
        .as_ref()
        .map_or_else(|| Place::file(path), |own| Place::line(path, own.line));
    let push = |facts: &mut Facts, to: StableName, name: &str| {
        facts.uses.push(UsesFact {
            from: from.clone(),
            target: UsesTarget::Part(to),
            fact: FactKind::RunsRoute,
            name: Some(name.to_owned()),
            place: place.clone(),
        });
    };
    // The files with a URL, and the first pattern that takes one of them.
    let mut known = true;
    let patterns = file.matcher.as_ref().map(|own| own.patterns.as_slice());
    let mut routes: Vec<(String, Option<&str>)> = Vec::new();
    for own in &facts.parts {
        let key = own.name.key();
        if !roots.iter().any(|root| at_or_below(root, key)) || own.name != part(&JS_FILE, key)? {
            continue;
        }
        let rest = own.entry_points.iter();
        let urls = own.pages.iter().map(|page| page.label.as_str()).chain(
            rest.filter(|entry| entry.interface == Interface::Rest)
                .filter_map(|entry| Some(entry.label.split_once(' ')?.1)),
        );
        let urls: BTreeSet<&str> = urls.filter(|url| url.starts_with('/')).collect();
        if urls.is_empty() {
            continue;
        }
        let mut first = None;
        for pattern in patterns.unwrap_or_default() {
            for url in &urls {
                match takes(pattern, url) {
                    Some(true) => first = first.or(Some(pattern.as_str())),
                    Some(false) => {}
                    None => known = false,
                }
            }
        }
        routes.push((key.to_owned(), first));
    }
    for root in roots {
        let mut stack = vec![root.clone()];
        while let Some(at) = stack.pop() {
            let mut below = routes.iter().filter(|(own, _)| at_or_below(&at, own));
            let first = below.clone().find_map(|(_, own)| *own);
            let all = below.all(|(_, own)| own.is_some());
            if all || patterns.is_none() || !known {
                let is_file = routes.iter().any(|(own, _)| *own == at);
                let to = part(if is_file { &JS_FILE } else { &JS_FOLDER }, &at)?;
                push(facts, to, first.filter(|_| known).unwrap_or("/"));
            } else if first.is_some() {
                let children: BTreeSet<String> = routes
                    .iter()
                    .filter(|(own, _)| at_or_below(&at, own) && *own != at)
                    .filter_map(|(own, _)| child(&at, own))
                    .collect();
                stack.extend(children);
            }
        }
    }
    Ok(())
}

/// The folder or the file directly in a folder that holds a file.
fn child(folder: &str, file: &str) -> Option<String> {
    let mut own = file;
    while folder_of(own) != folder {
        own = folder_of(own);
        if own.is_empty() {
            return None;
        }
    }
    Some(own.to_owned())
}

#[cfg(test)]
mod tests {
    use super::takes;

    #[test]
    fn the_patterns_of_a_matcher() {
        let not = "/((?!api|_next/static|favicon.ico).*)";
        for (pattern, route, found) in [
            (not, "/", Some(true)),
            (not, "/bikes/[id]", Some(true)),
            (not, "/api/bikes", Some(false)),
            ("/bikes/:path*", "/bikes", Some(true)),
            ("/bikes/:path*", "/bikes/[id]", Some(true)),
            ("/bikes/:path*", "/", Some(false)),
            ("/bikes/:path+", "/bikes", Some(false)),
            ("/bikes/:id", "/bikes/[id]", Some(true)),
            ("/bikes/:id", "/bikes/[id]/parts", Some(false)),
            ("/(.*)", "/bikes", Some(true)),
            ("/(en|fr)/x", "/en/x", None),
            ("/((?!.*\\..*|_next).*)", "/bikes", None),
        ] {
            assert_eq!(takes(pattern, route), found, "{pattern} {route}");
        }
    }
}
