//! The files that a page asks from its own site (33d, "The templates and
//! the scripts"): the scripts and the styles of a static folder. The
//! readers of each language with templates use it.

use crate::folder_call::is_browser_file;
use crate::folder_part::ServedFact;
use crate::repo_path::join;

/// The path from a folder of the tree, with `.` and `..` read; `None` for a
/// path that leaves the tree or that starts at the root of the disk.
#[must_use]
pub fn joined(folder: &str, path: &str) -> Option<String> {
    let folder = if folder.is_empty() { "." } else { folder };
    let inside = !path.starts_with('/');
    inside.then(|| join(folder, path))?
}

/// The file of an address of the site: in a folder that the code serves at
/// this address, else a file with the same path below one of the folders,
/// which is not sure.
#[must_use]
pub fn file(
    address: &str,
    folders: &[&str],
    served: &[ServedFact],
    holds: &dyn Fn(&str) -> bool,
) -> Option<(String, bool)> {
    let address = address.split(['?', '#']).next()?;
    let path = address
        .strip_prefix('/')
        .filter(|rest| !rest.starts_with('/'))?;
    let served = served.iter().find_map(|own| {
        let at = own.served_at.as_deref()?.trim_matches('/');
        let rest = match path.strip_prefix(at) {
            Some(rest) if at.is_empty() || rest.starts_with('/') => rest,
            _ => return None,
        };
        joined(&own.to_path, rest.trim_start_matches('/')).filter(|full| holds(full))
    });
    if let Some(served) = served {
        return Some((served, true));
    }
    let mut same = folders.iter().filter_map(|folder| joined(folder, path));
    same.find(|full| holds(full)).map(|same| (same, false))
}

/// The addresses of `<script src>` and `<link href>` that are fixed.
#[must_use]
pub fn addresses(text: &str) -> Vec<String> {
    let found = values(text).into_iter().filter_map(quoted);
    // `{{ … }}` is known only when the template runs; a version at the end
    // does not change the file.
    let is_fixed = |value: &String| {
        let own = value.split(['?', '#']).next().unwrap_or_default();
        !own.contains("{{")
    };
    found.filter(is_fixed).collect()
}

/// The names of the scripts and the styles in the addresses that a call
/// gives: `src="{{ asset("app.js") }}"`.
#[must_use]
pub fn named(text: &str) -> Vec<String> {
    let calls = values(text).into_iter().filter_map(|value| {
        let call = value.trim_start_matches(['"', '\'']).trim_start();
        let (call, _) = call.strip_prefix("{{")?.split_once("}}")?;
        let start = call.find(['"', '\''])?;
        let name = quoted(&call[start..])?;
        // A call with two texts can be a choice.
        let rest = &call[start + name.len() + 2..];
        (is_browser_file(&name) && !rest.contains(['"', '\''])).then_some(name)
    });
    calls.collect()
}

/// The text after `src=` of each `<script>` and `href=` of each `<link>`.
fn values(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for (tag, attribute) in [("<script", "src"), ("<link", "href")] {
        for part in text.split(tag).skip(1) {
            let mut rest = part;
            while let Some((before, after)) = rest.split_once(attribute) {
                if before.contains('>') {
                    break;
                }
                rest = after;
                let starts = before.ends_with(char::is_whitespace);
                let value = after.trim_start().strip_prefix('=');
                if let Some(value) = value.filter(|_| starts) {
                    found.push(value.trim_start());
                    break;
                }
            }
        }
    }
    found
}

/// The text in quotes at the start.
#[must_use]
pub fn quoted(text: &str) -> Option<String> {
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let (inside, _) = text[1..].split_once(quote)?;
    Some(inside.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scripts_and_the_styles_that_a_page_names() {
        let text = r#"<script defer src="/static/app.js?v={{ version }}"></script>
<script data-src="/no.js"></script><link rel="stylesheet" href='/static/a.css'>
<script src="{{ url }}"></script><script type="module" src="{{ self.asset("own.js") }}"></script>
<link rel="icon" href="{{ asset("icon.svg") }}"><script src='{{ pick("a.js", "b.js") }}'></script><script>let src = "/x.js";</script>"#;
        assert_eq!(
            addresses(text),
            ["/static/app.js?v={{ version }}", "/static/a.css"]
        );
        assert_eq!(named(text), ["own.js"]);
    }

    #[test]
    fn a_file_with_the_same_path_is_not_sure() {
        let holds = |path: &str| path == "web/app.js";
        assert_eq!(
            file("/web/app.js?v=3", &[""], &[], &holds),
            Some(("web/app.js".to_owned(), false))
        );
        assert_eq!(file("//cdn.example.com/a.js", &[""], &[], &holds), None);
    }
}
