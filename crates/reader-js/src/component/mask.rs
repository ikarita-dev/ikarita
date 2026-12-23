//! The text that the parser reads for a component file (25a, "The
//! lines", "The language of a block"; D377, D378): the bytes of the file,
//! where each byte outside the script blocks that are read is a space and
//! each line break stays. Also the HTML comment of a file with no script
//! description (D382) and the place of the description (the top).

use crate::doc::{FileDoc, is_for_a_tool, text_of};
use crate::parse::{Grammar, Import, JsFile};

use super::{Block, Flavor, scan};

/// The text of a component file for the parser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Masked {
    pub text: String,
    pub grammar: Grammar,
    /// The line of the tag of the first block in a language that the map
    /// cannot read.
    pub unread: Option<u32>,
    /// True when a block has no end: the file is read in part.
    pub open: bool,
    /// The `src` of each root script of Vue, with the line of its tag.
    pub sources: Vec<(String, u32)>,
    /// The HTML comment that is the first thing in the file, as a file
    /// comment.
    pub html_doc: Option<FileDoc>,
    /// The content of each script block that is read, in the order of the
    /// file.
    pub blocks: Vec<std::ops::Range<usize>>,
}

impl Masked {
    /// Adds to the facts of the masked text what the scanner found: the
    /// file is read in part when a block has no end; the `src` of a root
    /// script of Vue is an import; the HTML comment is the description
    /// when the script has none.
    pub(crate) fn finish(self, file: &mut JsFile) {
        file.partial |= self.open;
        file.unread = self.unread;
        for (name, line) in self.sources {
            if file.imports.len() < crate::parse::IMPORTS {
                file.imports.push(Import { name, line });
            }
        }
        file.imports.sort_by_key(|import| import.line);
        if file.doc.is_none() {
            file.doc = self.html_doc;
        }
    }
}

/// The line (from 1) of a byte.
fn line_at(text: &str, byte: usize) -> u32 {
    let breaks = text.as_bytes()[..byte.min(text.len())]
        .iter()
        .filter(|b| **b == b'\n')
        .count();
    u32::try_from(breaks).map_or(u32::MAX, |n| n.saturating_add(1))
}

/// The grammar of one block, or `None` for a language that the map cannot
/// read.
fn grammar_of(flavor: Flavor, block: &Block) -> Option<Grammar> {
    if flavor == Flavor::Astro {
        return Some(Grammar::TypeScript);
    }
    match block.lang.as_deref() {
        None | Some("js" | "javascript" | "jsx") => Some(Grammar::JavaScript),
        Some("ts" | "typescript") => Some(Grammar::TypeScript),
        Some("tsx") if flavor == Flavor::Vue => Some(Grammar::Tsx),
        Some(_) => None,
    }
}

/// The text of a component file for the parser.
pub(crate) fn mask(flavor: Flavor, text: &str) -> Masked {
    let found = scan(flavor, text);
    let mut bytes: Vec<u8> = text
        .bytes()
        .map(|b| if b == b'\n' || b == b'\r' { b } else { b' ' })
        .collect();
    let mut grammars: Vec<Grammar> = Vec::new();
    let mut unread = None;
    let mut open = false;
    let mut blocks = Vec::new();
    for block in &found.blocks {
        match grammar_of(flavor, block) {
            Some(grammar) => {
                grammars.push(grammar);
                blocks.push(block.content.clone());
                bytes[block.content.clone()]
                    .copy_from_slice(&text.as_bytes()[block.content.clone()]);
                open |= block.open;
            }
            None => {
                unread.get_or_insert(line_at(text, block.tag));
            }
        }
    }
    let grammar = match grammars.first() {
        Some(first) if grammars.iter().all(|g| g == first) => *first,
        Some(_) => Grammar::TypeScript,
        None => Grammar::JavaScript,
    };
    Masked {
        // Each copied range starts and ends at an ASCII byte, and each
        // other byte is a space or a line break: the text stays UTF-8.
        text: String::from_utf8(bytes).unwrap_or_default(),
        grammar,
        unread,
        open,
        sources: found
            .sources
            .into_iter()
            .map(|(src, at)| (src, line_at(text, at)))
            .collect(),
        html_doc: html_doc(text),
        blocks,
    }
}

/// The start of a file after a byte order mark and empty lines.
fn first_thing(text: &str) -> usize {
    let start = usize::from(text.starts_with('\u{feff}')) * 3;
    start + (text[start..].len() - text[start..].trim_start().len())
}

/// The HTML comment `<!-- … -->` that is the first thing in the file,
/// when it is not for a tool or a licence (25a, "The description",
/// rule 2).
fn html_doc(text: &str) -> Option<FileDoc> {
    let at = first_thing(text);
    let rest = text.get(at..)?.strip_prefix("<!--")?;
    let inner = &rest[..rest.find("-->")?];
    if is_for_a_tool(inner) {
        return None;
    }
    let first = line_at(text, at);
    let lines = inner
        .split('\n')
        .enumerate()
        .map(|(n, line)| {
            let n = u32::try_from(n).unwrap_or(u32::MAX);
            (first.saturating_add(n), line.trim().to_owned())
        })
        .collect();
    text_of(lines)
}
