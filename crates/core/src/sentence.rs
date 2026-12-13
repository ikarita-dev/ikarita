//! The first sentence of the text of a doc comment (02b, "The first
//! sentence"). The text is already uniform (see `describe`).

mod links;

pub(crate) use links::remove_link_targets;

/// The abbreviations before a `.` that does not end a sentence, in
/// lowercase.
const ABBREVIATIONS: &[&str] = &[
    "e.g", "i.e", "etc", "vs", "cf", "approx", "incl", "no", "fig", "mr", "mrs", "dr", "st",
];

/// The first sentence, or `None` when the text has no paragraph text or
/// the sentence is empty (then the doc comment counts as null).
pub(crate) fn first_sentence(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let sentence = match first_paragraph(&lines)? {
        Start::Heading(heading) => heading,
        Start::Paragraph(lines) => {
            let joined = lines
                .iter()
                .map(|line| line.trim())
                .collect::<Vec<_>>()
                .join(" ");
            let plain: Vec<char> = remove_link_targets(&joined).chars().collect();
            let end = sentence_end(&plain).unwrap_or(plain.len());
            plain[..end].iter().collect()
        }
    };
    let sentence = sentence.trim();
    (!sentence.is_empty()).then(|| sentence.to_owned())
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

/// The text of a list item without its marker (`- `, `* `, `+ `, or a
/// number and `. `), or `None` when the line is not a list item.
fn list_item_text(line: &str) -> Option<&str> {
    let line = line.trim_start();
    if let Some(text) = ["- ", "* ", "+ "]
        .iter()
        .find_map(|marker| line.strip_prefix(marker))
    {
        return Some(text);
    }
    let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits > 0 {
        line[digits..].strip_prefix(". ")
    } else {
        None
    }
}

fn is_list_item(line: &str) -> bool {
    list_item_text(line).is_some()
}

/// True when the line ends a paragraph: an empty line, a code block, a
/// heading or a list item.
fn ends_paragraph(line: &str) -> bool {
    is_empty(line) || fence(line).is_some() || is_heading(line) || is_list_item(line)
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
        // A list as the first block: the text of its first item.
        let (first, rest) = match list_item_text(lines[at]) {
            Some(text) => (text, at + 1),
            None => (lines[at], at + 1),
        };
        let mut paragraph = vec![first];
        paragraph.extend(
            lines[rest..]
                .iter()
                .take_while(|line| !ends_paragraph(line)),
        );
        return Some(Start::Paragraph(paragraph));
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
