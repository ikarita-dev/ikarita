//! The first sentence of the text of a doc comment (02b, "The first
//! sentence"). The text is already uniform (see `describe`).

mod links;

pub(crate) use links::remove_link_targets;

/// The abbreviations before a `.` that does not end a sentence, in
/// lowercase.
const ABBREVIATIONS: &[&str] = &[
    "e.g", "i.e", "etc", "vs", "cf", "approx", "incl", "no", "fig", "mr", "mrs", "dr", "st",
];

/// The first sentence, or `None` when the text has no paragraph text (then
/// the doc comment counts as null).
pub(crate) fn first_sentence(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let paragraph = match first_paragraph(&lines)? {
        Start::Heading(heading) => return Some(heading),
        Start::Paragraph(lines) => lines,
    };
    let joined = paragraph
        .iter()
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .join(" ");
    let plain: Vec<char> = remove_link_targets(&joined).chars().collect();
    let end = sentence_end(&plain).unwrap_or(plain.len());
    Some(plain[..end].iter().collect())
}

/// What step 2 and step 3 find: the text of the first heading when only
/// headings remain, or the lines of the first paragraph.
enum Start<'a> {
    Heading(String),
    Paragraph(Vec<&'a str>),
}

fn is_empty(line: &str) -> bool {
    line.trim().is_empty()
}

fn is_heading(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

/// The marker of a line that starts a code block.
fn fence(line: &str) -> Option<&'static str> {
    let line = line.trim_start();
    ["```", "~~~"]
        .into_iter()
        .find(|marker| line.starts_with(marker))
}

/// A list item: `- `, `* `, `+ `, or a number and `. `.
fn is_list_item(line: &str) -> bool {
    let line = line.trim_start();
    if ["- ", "* ", "+ "]
        .iter()
        .any(|start| line.starts_with(start))
    {
        return true;
    }
    let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    digits > 0 && line[digits..].starts_with(". ")
}

fn first_paragraph<'a>(lines: &[&'a str]) -> Option<Start<'a>> {
    let mut first_heading: Option<&str> = None;
    let mut at = 0;
    loop {
        // Step 2: skip the empty lines and the headings.
        while at < lines.len() && (is_empty(lines[at]) || is_heading(lines[at])) {
            if is_heading(lines[at]) {
                first_heading.get_or_insert(lines[at]);
            }
            at += 1;
        }
        if at == lines.len() {
            return first_heading.map(|heading| {
                Start::Heading(
                    heading
                        .trim()
                        .trim_start_matches('#')
                        .trim_matches(|c: char| c == ' ' || c == '#')
                        .to_owned(),
                )
            });
        }
        // Step 3: a code block at the start is skipped.
        if let Some(marker) = fence(lines[at]) {
            at += 1;
            while at < lines.len() && !lines[at].trim_start().starts_with(marker) {
                at += 1;
            }
            at = (at + 1).min(lines.len());
            continue;
        }
        let paragraph: Vec<&str> = lines[at..]
            .iter()
            .take_while(|line| {
                !is_empty(line) && fence(line).is_none() && !is_heading(line) && !is_list_item(line)
            })
            .copied()
            .collect();
        return if paragraph.is_empty() {
            None
        } else {
            Some(Start::Paragraph(paragraph))
        };
    }
}

/// The index just after the first end of a sentence (step 6), with the
/// closing `)`, `"` or `'` that follow the sign.
fn sentence_end(chars: &[char]) -> Option<usize> {
    let mut in_code = false;
    for (at, &sign) in chars.iter().enumerate() {
        if sign == '`' {
            // A backtick opens a code span only when another one closes it.
            in_code = !in_code && chars[at + 1..].contains(&'`');
            continue;
        }
        if in_code || !matches!(sign, '.' | '!' | '?') {
            continue;
        }
        let after = at
            + 1
            + chars[at + 1..]
                .iter()
                .take_while(|c| matches!(c, ')' | '"' | '\''))
                .count();
        if chars.get(after).is_some_and(|c| *c != ' ') {
            continue;
        }
        let next = chars[after..].iter().find(|c| **c != ' ');
        if next.is_some_and(|c| c.is_lowercase()) {
            continue;
        }
        if sign == '.' && !ends_with_word(&chars[..at]) {
            continue;
        }
        return Some(after);
    }
    None
}

/// True when the word before a `.` lets it end a sentence: it is not one
/// letter and not an abbreviation.
fn ends_with_word(before: &[char]) -> bool {
    let start = before
        .iter()
        .rposition(|c| *c == ' ')
        .map_or(0, |space| space + 1);
    let word: String = before[start..].iter().collect();
    let word = word.trim_start_matches(['(', '"', '\'']).to_lowercase();
    let mut letters = word.chars();
    let one_letter =
        matches!((letters.next(), letters.next()), (Some(c), None) if c.is_alphabetic());
    !one_letter && !ABBREVIATIONS.contains(&word.as_str())
}

#[cfg(test)]
mod tests;
