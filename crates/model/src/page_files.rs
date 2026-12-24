//! The files that a page asks from its own site (33d, "The templates and
//! the scripts"): the scripts and the styles of a static folder. The
//! readers of each language with templates use it.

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
    let mut found = Vec::new();
    for (tag, attribute) in [("<script", "src"), ("<link", "href")] {
        for part in text.split(tag).skip(1) {
            let inside = part.split('>').next().unwrap_or_default();
            let mut rest = inside;
            while let Some((before, after)) = rest.split_once(attribute) {
                rest = after;
                let starts = before.ends_with(char::is_whitespace);
                let value = after.trim_start().strip_prefix('=');
                let value = value.and_then(|value| quoted(value.trim_start()));
                if let Some(value) = value.filter(|_| starts) {
                    // `{{ … }}` is known only when the template runs; a
                    // version at the end does not change the file.
                    let fixed = value.split(['?', '#']).next().unwrap_or_default();
                    if !fixed.contains("{{") {
                        found.push(value);
                    }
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
<script src="{{ url }}"></script><script>let src = "/x.js";</script>"#;
        assert_eq!(
            addresses(text),
            ["/static/app.js?v={{ version }}", "/static/a.css"]
        );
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
