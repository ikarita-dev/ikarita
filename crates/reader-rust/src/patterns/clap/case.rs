//! The name of a clap variant in the case of `rename_all` (04d, step 5):
//! exactly the result of the `heck` crate 0.5, as `clap_derive` uses it.
//! The value of `rename_all` is read as clap reads it: its upper camel
//! case, in lowercase.

/// The words of a name, as `heck` splits them: at each character that is
/// not alphanumeric, at a lowercase letter before an uppercase one, and
/// before the last uppercase letter of a run that a lowercase letter
/// follows.
fn words(text: &str) -> Vec<&str> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mode {
        Boundary,
        Lowercase,
        Uppercase,
    }
    let mut found = Vec::new();
    for word in text.split(|c: char| !c.is_alphanumeric()) {
        let mut chars = word.char_indices().peekable();
        let mut start = 0;
        let mut mode = Mode::Boundary;
        while let Some((at, c)) = chars.next() {
            let Some(&(next_at, next)) = chars.peek() else {
                found.push(&word[start..]);
                break;
            };
            let next_mode = if c.is_lowercase() {
                Mode::Lowercase
            } else if c.is_uppercase() {
                Mode::Uppercase
            } else {
                mode
            };
            if next_mode == Mode::Lowercase && next.is_uppercase() {
                found.push(&word[start..next_at]);
                start = next_at;
                mode = Mode::Boundary;
            } else if mode == Mode::Uppercase && c.is_uppercase() && next.is_lowercase() {
                found.push(&word[start..at]);
                start = at;
                mode = Mode::Boundary;
            } else {
                mode = next_mode;
            }
        }
    }
    found
}

fn lowercase(word: &str) -> String {
    let mut text = String::new();
    let mut chars = word.chars().peekable();
    while let Some(c) = chars.next() {
        if c == 'Σ' && chars.peek().is_none() {
            text.push('ς');
        } else {
            text.extend(c.to_lowercase());
        }
    }
    text
}

fn uppercase(word: &str) -> String {
    word.chars().flat_map(char::to_uppercase).collect()
}

fn capitalize(word: &str) -> String {
    let mut chars = word.char_indices();
    let Some((_, first)) = chars.next() else {
        return String::new();
    };
    let mut text: String = first.to_uppercase().collect();
    if let Some((at, _)) = chars.next() {
        text.push_str(&lowercase(&word[at..]));
    }
    text
}

fn joined(text: &str, each: impl Fn(usize, &str) -> String, between: &str) -> String {
    words(text)
        .iter()
        .enumerate()
        .map(|(at, word)| each(at, word))
        .collect::<Vec<_>>()
        .join(between)
}

fn upper_camel(text: &str) -> String {
    joined(text, |_, word| capitalize(word), "")
}

fn snake(text: &str) -> String {
    joined(text, |_, word| lowercase(word), "_")
}

fn shouty_snake(text: &str) -> String {
    joined(text, |_, word| uppercase(word), "_")
}

/// The name of a variant in the case of the value of `rename_all`, or
/// in kebab case when there is none. A value that clap refuses counts as
/// none.
pub(crate) fn variant_name(variant: &str, rename_all: Option<&str>) -> String {
    let style = rename_all.map(|value| upper_camel(value).to_lowercase());
    match style.as_deref() {
        Some("camel" | "camelcase") => joined(
            variant,
            |at, word| {
                if at == 0 {
                    lowercase(word)
                } else {
                    capitalize(word)
                }
            },
            "",
        ),
        Some("pascal" | "pascalcase") => upper_camel(variant),
        Some("screamingsnake" | "screamingsnakecase") => shouty_snake(variant),
        Some("snake" | "snakecase") => snake(variant),
        Some("lower" | "lowercase") => snake(variant).replace('_', ""),
        Some("upper" | "uppercase") => shouty_snake(variant).replace('_', ""),
        Some("verbatim" | "verbatimcase") => variant.to_owned(),
        _ => joined(variant, |_, word| lowercase(word), "-"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kebab_case_as_heck_gives_it() {
        let cases = [
            ("ExportCsv", "export-csv"),
            ("ListOpen", "list-open"),
            ("XMLHttpRequest", "xml-http-request"),
            ("SHOUTY_SNAKE_CASE", "shouty-snake-case"),
            (
                "this-contains_ ALLKinds OfWord_Boundaries",
                "this-contains-all-kinds-of-word-boundaries",
            ),
            ("XΣXΣ baﬄe", "xσxς-baﬄe"),
            ("V2Api", "v2-api"),
        ];
        for (text, kebab) in cases {
            assert_eq!(variant_name(text, None), kebab, "{text}");
        }
    }

    #[test]
    fn each_value_of_rename_all() {
        let cases = [
            ("kebab-case", "export-csv"),
            ("camelCase", "exportCsv"),
            ("PascalCase", "ExportCsv"),
            ("SCREAMING_SNAKE_CASE", "EXPORT_CSV"),
            ("snake_case", "export_csv"),
            ("lower", "exportcsv"),
            ("UPPER", "EXPORTCSV"),
            ("verbatim", "ExportCsv"),
            ("unknown", "export-csv"),
        ];
        for (style, name) in cases {
            assert_eq!(variant_name("ExportCsv", Some(style)), name, "{style}");
        }
    }
}
