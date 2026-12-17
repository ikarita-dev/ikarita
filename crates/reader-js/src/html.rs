//! What the reader takes from an HTML file (19a, "The configuration that
//! the reader reads as data", "Step 3"): the `src` of each `<script>`, and
//! whether the text is a page or the template of a server.

/// The `src` of each `<script>` tag, in the order of the file, without
/// the part from a `?` or a `#`. An address with `://` or `//` at its
/// start is not a file of the tree, and is left out.
pub(crate) fn scripts(text: &str) -> Vec<String> {
    let lower = text.to_ascii_lowercase();
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("<script") {
        let start = from + at + "<script".len();
        let end = lower[start..]
            .find('>')
            .map_or(lower.len(), |end| start + end);
        if let Some(src) = attribute(&text[start..end], &lower[start..end], "src") {
            let src = src.split(['?', '#']).next().unwrap_or_default();
            if !src.is_empty() && !src.contains("://") && !src.starts_with("//") {
                found.push(src.to_owned());
            }
        }
        from = end;
    }
    found
}

/// The value of an attribute of a tag, quoted or not.
fn attribute<'a>(tag: &'a str, lower: &str, name: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(at) = lower[from..].find(name) {
        let start = from + at;
        from = start + name.len();
        let before = lower[..start].chars().next_back();
        if !before.is_some_and(char::is_whitespace) {
            continue;
        }
        let rest = lower[from..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else {
            continue;
        };
        let offset = tag.len() - rest.len();
        let value = tag[offset..].trim_start();
        return Some(match value.chars().next() {
            Some(quote @ ('"' | '\'')) => {
                let inner = &value[1..];
                &inner[..inner.find(quote).unwrap_or(inner.len())]
            }
            _ => {
                let end = value
                    .find(|c: char| c.is_whitespace() || c == '>')
                    .unwrap_or(value.len());
                &value[..end]
            }
        });
    }
    None
}

/// True for a page: the text starts with `<!doctype` or `<html` after
/// spaces, in any case, and holds none of `{{`, `{%` and `<%`.
pub(crate) fn is_page(text: &str) -> bool {
    let start: String = text
        .trim_start()
        .chars()
        .take(9)
        .collect::<String>()
        .to_ascii_lowercase();
    (start.starts_with("<!doctype") || start.starts_with("<html"))
        && !["{{", "{%", "<%"].iter().any(|mark| text.contains(mark))
}

#[cfg(test)]
mod tests {
    use super::{is_page, scripts};

    #[test]
    fn the_src_of_each_script() {
        let text = r#"<!DOCTYPE html><script type="module" src="/src/main.tsx?v=1"></script>
<SCRIPT src='js/a.js' defer></SCRIPT><script>let src = 1;</script>
<script src=b.js></script><script src="https://cdn.example/x.js"></script>"#;
        assert_eq!(scripts(text), ["/src/main.tsx", "js/a.js", "b.js"]);
    }

    #[test]
    fn a_template_of_a_server_is_no_page() {
        assert!(is_page("  <!doctype html><p>a</p>"));
        assert!(is_page("<HTML>"));
        assert!(!is_page("<!doctype html>{{ title }}"));
        assert!(!is_page("<div></div>"));
        assert!(!is_page("<!doctype html><%= x %>"));
    }
}
