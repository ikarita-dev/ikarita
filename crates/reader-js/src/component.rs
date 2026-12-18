//! The block scanner of the component files (25a, "The blocks"; D376):
//! the script blocks of a `.vue`, `.svelte` or `.astro` file, with the
//! rules of their compilers. A script block is raw text up to its first
//! `</script`, as in HTML. The scanner reads the file one time, from its
//! start; it parses no markup beyond the tags that it needs.

mod mask;
mod tag;

pub(crate) use mask::mask;
pub use mask::{Top, top_of};

use std::collections::HashSet;
use std::ops::Range;

use tag::{Tag, after_comment, after_gt, end_at, find_end, start_tag};

/// The framework of a component file, by its extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flavor {
    Vue,
    Svelte,
    Astro,
}

impl Flavor {
    /// The flavor of a path, or `None` for a file that is no component.
    pub(crate) fn of(path: &str) -> Option<Self> {
        match crate::paths::extension(path)? {
            "vue" => Some(Flavor::Vue),
            "svelte" => Some(Flavor::Svelte),
            "astro" => Some(Flavor::Astro),
            _ => None,
        }
    }
}

/// One script block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Block {
    /// The bytes of its content.
    pub content: Range<usize>,
    /// The byte of its start tag, or of the first `---` of Astro.
    pub tag: usize,
    /// The value of `lang`, in lowercase.
    pub lang: Option<String>,
    /// True when it has no end: it runs to the end of the file.
    pub open: bool,
}

/// The blocks of a file, and the `src` of each root script of Vue with
/// the byte of its tag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Scan {
    pub blocks: Vec<Block>,
    pub sources: Vec<(String, usize)>,
}

/// The elements of HTML that hold nothing.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// The types of a script that is code (25a).
const CODE_TYPES: [&str; 4] = [
    "module",
    "text/javascript",
    "application/javascript",
    "text/typescript",
];

/// The script blocks of a file of the flavor.
pub(crate) fn scan(flavor: Flavor, text: &str) -> Scan {
    let mut scan = Scan::default();
    match flavor {
        Flavor::Astro => {
            let start = match fence(text) {
                Some(block) => {
                    let after = block.content.end;
                    let end = text[after..]
                        .find('\n')
                        .map_or(text.len(), |n| after + n + 1);
                    let end = if block.open { text.len() } else { end };
                    scan.blocks.push(block);
                    end
                }
                None => 0,
            };
            scripts_at_any_depth(text, start, &mut scan);
        }
        Flavor::Vue | Flavor::Svelte => root(flavor, text, &mut scan),
    }
    scan
}

/// The frontmatter of Astro: after a byte order mark and empty lines, a
/// first line `---`; it ends at the next line `---`.
fn fence(text: &str) -> Option<Block> {
    let mut at = usize::from(text.starts_with('\u{feff}')) * 3;
    loop {
        let end = text[at..].find('\n').map_or(text.len(), |n| at + n + 1);
        let line = &text[at..end];
        if line.trim().is_empty() && end < text.len() {
            at = end;
            continue;
        }
        if line.trim_end() != "---" {
            return None;
        }
        let tag = at;
        let start = end;
        let mut next = start;
        while next < text.len() {
            let after = text[next..].find('\n').map_or(text.len(), |n| next + n + 1);
            if text[next..after].trim_end() == "---" {
                return Some(Block {
                    content: start..next,
                    tag,
                    lang: None,
                    open: false,
                });
            }
            next = after;
        }
        return Some(Block {
            content: start..text.len(),
            tag,
            lang: None,
            open: true,
        });
    }
}

/// Each `<script>` of the template of Astro, at any depth.
fn scripts_at_any_depth(text: &str, mut at: usize, scan: &mut Scan) {
    while let Some(found) = text[at..].find('<') {
        let start = at + found;
        if text[start..].starts_with("<!--") {
            at = after_comment(text, start);
            continue;
        }
        match start_tag(text, start, true) {
            Some(tag) if tag.name.eq_ignore_ascii_case("script") => {
                at = script(Flavor::Astro, text, start, &tag, scan);
            }
            _ => at = start + 1,
        }
    }
}

/// The elements at the root of a Vue or Svelte file.
fn root(flavor: Flavor, text: &str, scan: &mut Scan) {
    let braces = flavor == Flavor::Svelte;
    // The names with no end tag after a place: no later element of the
    // same name has one, so the scan of the file stays linear.
    let mut no_end: HashSet<String> = HashSet::new();
    let mut at = 0;
    while let Some(found) = text[at..].find('<') {
        let start = at + found;
        let rest = &text[start..];
        if rest.starts_with("<!--") {
            at = after_comment(text, start);
            continue;
        }
        if rest.starts_with("</") || rest.starts_with("<!") {
            at = after_gt(text, start);
            continue;
        }
        let Some(tag) = start_tag(text, start, braces) else {
            at = start + 1;
            continue;
        };
        let name = tag.name.to_ascii_lowercase();
        at = if tag.closed {
            tag.end
        } else if name == "script" {
            script(flavor, text, start, &tag, scan)
        } else if name == "style"
            || (flavor == Flavor::Vue
                && (name != "template" || tag.get("lang").is_some_and(|l| l != "html")))
        {
            raw_end(text, tag.end, tag.name)
        } else if (flavor == Flavor::Svelte && VOID.contains(&name.as_str()))
            || no_end.contains(&name)
        {
            tag.end
        } else {
            matching_end(text, tag.end, tag.name, braces).unwrap_or_else(|| {
                no_end.insert(name);
                tag.end
            })
        };
    }
}

/// The byte after the end tag of a raw text element, or the length of
/// the text.
fn raw_end(text: &str, from: usize, name: &str) -> usize {
    find_end(text, from, name).map_or(text.len(), |end| after_gt(text, end))
}

/// The byte after the end tag that matches an element, counting only
/// the tags of the same name; `None` when it has no end.
fn matching_end(text: &str, from: usize, name: &str, braces: bool) -> Option<usize> {
    let mut depth = 1usize;
    let mut at = from;
    while let Some(found) = text[at..].find('<') {
        let start = at + found;
        let rest = &text[start..];
        if rest.starts_with("<!--") {
            at = after_comment(text, start);
            continue;
        }
        if end_at(text, start, name) {
            depth -= 1;
            at = after_gt(text, start);
            if depth == 0 {
                return Some(at);
            }
            continue;
        }
        match start_tag(text, start, braces) {
            Some(tag) if tag.name.eq_ignore_ascii_case(name) => {
                depth += usize::from(!tag.closed);
                at = tag.end;
            }
            _ => at = start + 1,
        }
    }
    None
}

/// Adds the block of one script, and gives the byte after it.
fn script(flavor: Flavor, text: &str, start: usize, tag: &Tag<'_>, scan: &mut Scan) -> usize {
    let end = find_end(text, tag.end, "script");
    let content = tag.end..end.unwrap_or(text.len());
    let after = end.map_or(text.len(), |end| after_gt(text, end));
    let code = tag
        .get("type")
        .is_none_or(|kind| CODE_TYPES.contains(&kind.trim().to_ascii_lowercase().as_str()));
    let src = tag.get("src").filter(|src| !src.is_empty());
    if flavor == Flavor::Vue
        && let Some(src) = src
    {
        scan.sources.push((src.to_owned(), start));
    }
    let empty = text[content.clone()].trim().is_empty();
    if code && !(src.is_some() && empty) {
        scan.blocks.push(Block {
            content,
            tag: start,
            lang: tag.get("lang").map(str::to_ascii_lowercase),
            open: end.is_none(),
        });
    }
    after
}

#[cfg(test)]
mod tests;
