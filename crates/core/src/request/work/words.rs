//! The words of each row of the open folder of the helpers: a verb first, or a number of functions or of files.

use super::files::Files;
use crate::flow::service_word;
use crate::request::numbers::count;

/// The most characters of the name and the words of one row.
const ROOM: usize = 40;

/// The word of a kind that no list of the tool knows.
const CALLS: &str = "calls";

/// The functions of a file before a service, by the word of the service.
const FUNCTIONS: [(&str, &str); 3] = [
    ("sends e-mails", "e-mail"),
    ("takes payments", "payment"),
    ("sends messages", "message"),
];

/// What the service at the end of the way does: `sends e-mails`.
pub(super) fn end_of_way(files: &Files, at: usize) -> Option<&'static str> {
    let mut words = files
        .reached(at)
        .filter_map(|(_, part)| service_word(&part.word).filter(|word| *word != CALLS));
    words.next()
}

/// The words of a row beside its name.
pub(super) fn of(files: &Files, at: usize, name: &str, between: bool) -> String {
    let room = ROOM.saturating_sub(name.chars().count());
    let fits = |text: &String| text.chars().count() <= room;
    let mut words: Vec<String> = Vec::new();
    if files.signs_in(at) {
        words.push("signs in".to_owned());
    }
    for part in files.services.get(&at).into_iter().flatten() {
        let word = match service_word(&part.word) {
            Some(word) if word != CALLS && word != "asks" => word.to_owned(),
            _ => format!("asks {}", part.label),
        };
        if !words.contains(&word) {
            words.push(word);
        }
    }
    if let Some(first) = words.first() {
        let whole = words.join(", ");
        if fits(&whole) {
            return whole;
        }
        let left = words.len() - 1;
        let short = match left {
            0 => first.clone(),
            _ => format!("{first} +{left}"),
        };
        return match fits(&short) || !first.starts_with("asks ") {
            true => short,
            false if left == 0 => "asks a service".to_owned(),
            false => format!("asks {} services", words.len()),
        };
    }
    if between && let Some(text) = functions(files, at) {
        return text;
    }
    let tables = files.tables(at);
    if let Some(first) = tables.first() {
        let whole = match tables.len() - 1 {
            0 => format!("asks {first}"),
            left => format!("asks {first} +{left}"),
        };
        return match fits(&whole) {
            true => whole,
            false => format!("asks {}", count(tables.len(), "table", "tables")),
        };
    }
    if files.asks(at) {
        return "asks the database".to_owned();
    }
    match files.users(at) {
        1 => "1 file uses it".to_owned(),
        users => format!("{users} files use it"),
    }
}

/// `19 e-mail functions`: only for a kind with a plain word, and only when
/// the count is certain.
fn functions(files: &Files, at: usize) -> Option<String> {
    files.reached(at).find_map(|(to, part)| {
        let word = service_word(&part.word)?;
        let (_, kind) = FUNCTIONS.iter().find(|(own, _)| *own == word)?;
        let functions = files.functions(at, to)?;
        Some(match functions {
            1 => format!("1 {kind} function"),
            many => format!("{many} {kind} functions"),
        })
    })
}
