//! The doc comment of one Go file (05b, "Descriptions", steps 2 to 4):
//! the comment groups before the package clause, the group just before
//! it, and its text by the rules of Go.

/// One `comment` node before the package clause, with its first and last
/// line (from 1) and its text, markers included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Comment<'a> {
    pub first_line: u32,
    pub last_line: u32,
    pub text: &'a str,
}

/// The doc comment of one file: its text, the line of the first comment
/// line whose text it keeps and the line of the last one (not a directive,
/// not an empty line, not a line with only `/*`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct FileDoc {
    pub text: String,
    pub first_line: u32,
    pub last_line: u32,
}

/// The doc comment of a file from its comments before the package clause
/// (in their order) and the line of the package clause. `None` when no
/// group ends on the line just before the package clause, or when the
/// text of that group is empty.
pub(crate) fn file_doc(comments: &[Comment<'_>], package_line: u32) -> Option<FileDoc> {
    let last = comments.last()?;
    if last.last_line.checked_add(1)? != package_line {
        return None;
    }
    // The group is the run that ends with the last comment: each comment
    // starts on the line where the one before it ends, or on the next.
    let mut start = comments.len() - 1;
    while start > 0 {
        let before = &comments[start - 1];
        let next = &comments[start];
        if next.first_line > before.last_line.saturating_add(1) {
            break;
        }
        start -= 1;
    }
    let group = &comments[start..];
    let mut lines: Vec<(u32, String)> = Vec::new();
    for comment in group {
        comment_lines(comment, &mut lines);
    }
    tidy(&mut lines);
    let last_line = lines.last()?.0;
    let text: Vec<&str> = lines.iter().map(|(_, line)| line.as_str()).collect();
    Some(FileDoc {
        text: text.join("\n"),
        first_line: lines.first()?.0,
        last_line,
    })
}

/// The lines of one comment, each with its line in the file (05b, step
/// 3.1 and 3.2).
fn comment_lines(comment: &Comment<'_>, lines: &mut Vec<(u32, String)>) {
    if let Some(rest) = comment.text.strip_prefix("//") {
        if let Some(text) = rest.strip_prefix(' ') {
            lines.push((comment.first_line, text.to_owned()));
        } else if !is_directive(rest) {
            lines.push((comment.first_line, rest.to_owned()));
        }
        return;
    }
    let inner = comment
        .text
        .strip_prefix("/*")
        .map(|rest| rest.strip_suffix("*/").unwrap_or(rest))
        .unwrap_or(comment.text);
    let mut line = comment.first_line;
    for text in inner.split('\n') {
        lines.push((line, text.strip_suffix('\r').unwrap_or(text).to_owned()));
        line = line.saturating_add(1);
    }
}

/// True for the rest of a `//` comment that is a directive: it starts
/// with `line `, `extern ` or `export `, or has the form
/// `<lowercase letters and digits>:<a lowercase letter or digit>…`.
fn is_directive(rest: &str) -> bool {
    if ["line ", "extern ", "export "]
        .iter()
        .any(|prefix| rest.starts_with(prefix))
    {
        return true;
    }
    let lower = |byte: &u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let Some((head, tail)) = rest.split_once(':') else {
        return false;
    };
    !head.is_empty()
        && head.bytes().all(|byte| lower(&byte))
        && tail.bytes().next().is_some_and(|byte| lower(&byte))
}

/// Step 3.3: no spaces or tabs at the end of a line, no empty line at the
/// start or at the end, and one empty line for each run of empty lines.
fn tidy(lines: &mut Vec<(u32, String)>) {
    for (_, text) in lines.iter_mut() {
        let end = text.trim_end_matches([' ', '\t']).len();
        text.truncate(end);
    }
    let mut kept: Vec<(u32, String)> = Vec::with_capacity(lines.len());
    for (line, text) in lines.drain(..) {
        let empty = text.is_empty();
        let after_empty = kept.last().is_none_or(|(_, last)| last.is_empty());
        if empty && after_empty {
            continue;
        }
        kept.push((line, text));
    }
    while kept.last().is_some_and(|(_, text)| text.is_empty()) {
        kept.pop();
    }
    *lines = kept;
}

#[cfg(test)]
mod tests;
