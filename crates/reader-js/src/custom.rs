//! The custom description template (23a, "Custom"; D353): when the file
//! comment of a file matches the template of `ikarita.toml`, its
//! description is only the text at the place of `{description}`. The
//! fixed text of the template is not part of it.

use std::collections::HashMap;

use crate::child::Read;
use crate::doc::{FileDoc, lines_of, text_of};

/// The place of the text of the person in a template.
pub const PLACE: &str = "{description}";

/// A custom template as the reader sees a file comment: its lines with no
/// comment markers, cut at the place of `{description}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Custom {
    before: Vec<String>,
    prefix: String,
    suffix: String,
    after: Vec<String>,
}

impl Custom {
    /// The template of a text, or `None` when the reader does not find
    /// `{description}` in it as a file comment (for example after a line
    /// that starts with `@`, where the description stops).
    #[must_use]
    pub fn new(template: &str) -> Option<Self> {
        let template = template.trim();
        let group: Vec<(&str, u32)> = if template.starts_with("/*") {
            vec![(template, 1)]
        } else {
            (1..)
                .zip(template.lines())
                .map(|(n, line)| (line.trim(), n))
                .collect()
        };
        let doc = text_of(lines_of(&group))?;
        let lines: Vec<&str> = doc.text.split('\n').collect();
        let at = lines.iter().position(|line| line.contains(PLACE))?;
        let (prefix, suffix) = lines[at].split_once(PLACE)?;
        Some(Custom {
            before: lines[..at].iter().map(|line| (*line).to_owned()).collect(),
            prefix: prefix.trim_start().to_owned(),
            suffix: suffix.trim_end().to_owned(),
            after: lines[at + 1..]
                .iter()
                .map(|line| (*line).to_owned())
                .collect(),
        })
    }

    /// The description in a file comment that matches the template, or
    /// `None` when it does not match or holds no text of its own.
    #[must_use]
    pub fn strip(&self, text: &str) -> Option<String> {
        let lines: Vec<&str> = text.split('\n').collect();
        let fixed = self.before.len() + self.after.len();
        if lines.len() <= fixed {
            return None;
        }
        let same = |a: &[&str], b: &[String]| a.iter().zip(b).all(|(a, b)| a.trim() == b.trim());
        let tail = lines.len() - self.after.len();
        if !same(&lines[..self.before.len()], &self.before) || !same(&lines[tail..], &self.after) {
            return None;
        }
        let middle = lines[self.before.len()..tail].join("\n");
        let middle = middle.trim();
        let middle = middle.strip_prefix(self.prefix.trim_end())?;
        let middle = middle.strip_suffix(self.suffix.trim_start())?.trim();
        (!middle.is_empty()).then(|| middle.to_owned())
    }

    /// The file comment with the fixed text of the template removed.
    fn of_doc(&self, doc: &FileDoc) -> Option<FileDoc> {
        let text = self.strip(&doc.text)?;
        let count = |lines: &[String]| u32::try_from(lines.len()).unwrap_or(u32::MAX);
        let first_line = doc.first_line.saturating_add(count(&self.before));
        Some(FileDoc {
            text,
            first_line,
            last_line: doc
                .last_line
                .saturating_sub(count(&self.after))
                .max(first_line),
        })
    }
}

/// Removes the fixed text of the template from each file comment that
/// matches it.
pub(crate) fn apply(custom: &Custom, reads: &mut HashMap<String, Read>) {
    for read in reads.values_mut() {
        if let Read::File { file, .. } = read
            && let Some(doc) = file.doc.as_ref().and_then(|doc| custom.of_doc(doc))
        {
            file.doc = Some(doc);
        }
    }
}

#[cfg(test)]
mod tests;
