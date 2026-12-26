//! The Ruby code of a view (33h): the code of ERB with its lines, and the
//! code of each line of Haml or Slim. The text around it is left out.

/// The Ruby code of a view with this path.
pub(super) fn code(path: &str, source: &str) -> String {
    match path.rsplit('.').next() {
        Some("erb") => erb(source),
        Some("haml" | "slim") => lines(source),
        Some("jbuilder" | "builder" | "ruby" | "rb" | "rabl" | "arb") => source.to_owned(),
        _ => String::new(),
    }
}

fn erb(source: &str) -> String {
    let mut out = String::new();
    let mut rest = source;
    while let Some(start) = rest.find("<%") {
        out.extend(rest[..start].chars().filter(|c| *c == '\n'));
        rest = &rest[start + 2..];
        let end = rest.find("%>").unwrap_or(rest.len());
        let own = &rest[..end];
        rest = rest.get(end + 2..).unwrap_or_default();
        if own.starts_with(['#', '%']) {
            out.extend(own.chars().filter(|c| *c == '\n'));
            continue;
        }
        let own = own
            .trim_start_matches(['=', '-', '|'])
            .trim_end_matches('-');
        out.push_str(own);
        // A comment at the end of the code ends there.
        out.push_str(if own.contains('#') { "\n" } else { ";" });
    }
    out
}

/// The words that open or continue a block: the rest of the line is an
/// expression of its own.
const WORDS: [&str; 9] = [
    "if ", "unless ", "elsif ", "case ", "when ", "while ", "until ", "in ", "return ",
];

fn lines(source: &str) -> String {
    let mut out = String::new();
    let mut open = String::new();
    for line in source.lines() {
        let line = line.trim();
        if open.is_empty() && (line.starts_with("-#") || line.starts_with("/")) {
            continue;
        }
        // Attributes and arguments can go on in the next line.
        open.push_str(line);
        if (line.ends_with([',', '{', '(', '|'])) && open.len() < 10_000 {
            open.push(' ');
            continue;
        }
        let whole = std::mem::take(&mut open);
        line_of(&whole, &mut out);
        out.push('\n');
    }
    out
}

fn line_of(line: &str, out: &mut String) {
    let mut rest = line;
    if rest.starts_with(['%', '.', '#']) && !rest.starts_with("#{") {
        let is_name = |c: char| c.is_ascii_alphanumeric() || "%.#-_:@".contains(c);
        rest = rest.trim_start_matches(is_name);
        while let Some((open, close)) = match rest.chars().next() {
            Some('{') => Some(('{', '}')),
            Some('(') => Some(('(', ')')),
            Some('[') => Some(('[', ']')),
            _ => None,
        } {
            let Some(end) = closed(rest, open, close) else {
                return;
            };
            if open == '{' {
                out.push_str("attributes(");
                out.push_str(&rest[..=end]);
                out.push_str(");");
            } else if open == '[' {
                out.push_str(&rest[1..end]);
                out.push(';');
            }
            rest = &rest[end + 1..];
        }
        rest = rest.trim_start_matches(['<', '>']);
    }
    let code = ["!=", "&=", "==", "=", "-", "~"]
        .iter()
        .find_map(|sign| rest.strip_prefix(sign));
    match code {
        Some(code) => statement(code.trim_start_matches(['=', ' ', '>', '<']), out),
        None => {
            // `#{…}` in a text.
            while let Some(start) = rest.find("#{") {
                rest = &rest[start + 1..];
                let Some(end) = closed(rest, '{', '}') else {
                    return;
                };
                out.push_str(&rest[1..end]);
                out.push(';');
                rest = &rest[end + 1..];
            }
        }
    }
}

fn statement(code: &str, out: &mut String) {
    let code = code.trim();
    if matches!(code, "else" | "end" | "begin" | "ensure") {
        return;
    }
    let code = WORDS
        .iter()
        .find_map(|word| code.strip_prefix(word))
        .unwrap_or(code);
    out.push_str(code);
    let words = code.rsplit_once(" do").map(|(_, end)| end.trim());
    if words.is_some_and(|end| end.is_empty() || (end.starts_with('|') && end.ends_with('|'))) {
        out.push_str("; end");
    }
}

/// The end of a bracket that opens at the start, outside the texts.
fn closed(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0_usize;
    let mut quote = None;
    for (at, c) in text.char_indices() {
        match quote {
            Some(own) if c == own => quote = None,
            Some(_) => {}
            None if matches!(c, '"' | '\'') => quote = Some(c),
            None if c == open => depth += 1,
            None if c == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            None => {}
        }
    }
    None
}
