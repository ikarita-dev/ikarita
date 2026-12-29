use ikarita_model::{Place, Text};

use crate::manifest::Manifest;
use crate::parse::{Class, Doc, PyFile};
use crate::paths::{INIT, file_name, folder_of};

/// The descriptions that a tool writes into a new project.
const TEMPLATES: [&str; 2] = [
    "Add your description here",
    "Default template for PDM package",
];
/// The words that a text can have beside a name and still say nothing.
const EMPTY: [&str; 14] = [
    "a",
    "class",
    "classes",
    "file",
    "for",
    "function",
    "functions",
    "module",
    "of",
    "package",
    "script",
    "the",
    "utilities",
    "utils",
];

/// The `description` of the manifest, when it is the text of the project.
pub(crate) fn of_manifest(manifest: &Manifest) -> Option<Text> {
    let (text, path, line) = manifest.description.as_ref()?;
    (!TEMPLATES.contains(&text.trim())).then(|| Text {
        text: text.clone(),
        place: Place::line(path, *line),
        last_line: *line,
    })
}

/// The name in small letters and digits, with no `s` at its end.
fn bare(name: &str) -> String {
    let name: String = name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase();
    name.strip_suffix('s').unwrap_or(&name).to_owned()
}

/// True for a text that only repeats a name of the file (32b, D618).
fn repeats(text: &str, path: &str) -> bool {
    let folder = file_name(folder_of(path));
    let stem = file_name(path)
        .rsplit_once('.')
        .map_or("", |(stem, _)| stem);
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|word| !EMPTY.contains(&word.to_ascii_lowercase().trim_matches('.')))
        .collect();
    let text = bare(&words.concat());
    let names = if file_name(path) == INIT {
        vec![bare(folder)]
    } else {
        vec![bare(stem), bare(&format!("{folder}{stem}"))]
    };
    let dotted = bare(&path.replace(".py", ""));
    text.is_empty()
        || names.contains(&text)
        || (text.len() > 3 && dotted.ends_with(&text) && words.len() == 1)
}

/// True for a paragraph that warns the developer: it does not say what the
/// file does (D667).
fn is_note(text: &str) -> bool {
    ["NOTE:", "WARNING:", "TODO:", "FIXME:", "DEPRECATED:"]
        .iter()
        .any(|word| text.starts_with(word))
}

/// The text of a docstring that says something about the file: a first
/// paragraph that only repeats a name goes.
fn text(path: &str, name: &str, doc: &Doc) -> Option<Text> {
    let mut rest = doc.text.as_str();
    loop {
        let (first, after) = rest.split_once("\n\n").unwrap_or((rest, ""));
        if !repeats(first, path) && bare(first) != bare(name) && !is_note(first) {
            break;
        }
        rest = after.trim_start();
        if rest.is_empty() {
            return None;
        }
    }
    Some(Text {
        text: rest.to_owned(),
        place: Place::line(path, doc.first_line),
        last_line: doc.last_line,
    })
}

/// The docstring of a class that makes a table, when it says more than the
/// name of the class.
pub(crate) fn of_table(path: &str, class: &Class) -> Option<Text> {
    let own = text(path, &class.name, class.doc.as_ref()?)?;
    let first = own.text.split("\n\n").next().unwrap_or_default();
    // `User model.`, `The users table`.
    let is_word = |word: &&str| {
        let word = word.to_ascii_lowercase();
        let word = word.trim_matches('.');
        !EMPTY.contains(&word) && !["model", "table"].contains(&word)
    };
    let words: Vec<&str> = first.split_whitespace().filter(is_word).collect();
    (bare(&words.concat()) != bare(&class.name) && !words.is_empty()).then_some(own)
}

/// The docstring of the module.
pub(crate) fn of_module(path: &str, file: &PyFile) -> Option<Text> {
    text(path, "", file.doc.as_ref()?)
}

/// The description of a code file (32b, D618): the docstring of the module,
/// else of its one public class.
pub(crate) fn of_file(path: &str, file: &PyFile) -> Option<Text> {
    of_module(path, file).or_else(|| {
        let mut public = file
            .classes
            .iter()
            .filter(|class| !class.name.starts_with('_'));
        let class = public.next()?;
        // The text of a small class beside other code does not describe
        // the file (D667).
        if public.next().is_some() || !class.main {
            return None;
        }
        text(path, &class.name, class.doc.as_ref()?)
    })
}

#[cfg(test)]
mod tests {
    use ikarita_model::CodeParser as _;

    use super::of_file;
    use crate::parse::PyParser;

    fn description(path: &str, source: &str) -> Option<String> {
        let file = PyParser::new().expect("a parser").code(source);
        of_file(path, &file).map(|text| text.text)
    }

    #[test]
    fn the_module_wins_then_its_one_public_class() {
        let class =
            "class Order:\n    \"\"\"One purchase.\"\"\"\nclass _Row:\n    \"\"\"A row.\"\"\"\n";
        assert_eq!(
            description("shop/order.py", class).as_deref(),
            Some("One purchase.")
        );
        let both = format!("\"\"\"Orders and refunds.\"\"\"\n{class}");
        assert_eq!(
            description("shop/order.py", &both).as_deref(),
            Some("Orders and refunds.")
        );
        let small = format!("{class}{}", "NAME = 'a value of the settings'\n".repeat(9));
        assert_eq!(description("shop/env.py", &small), None);
        let two = format!("{class}class Line: pass\n");
        assert_eq!(description("shop/order.py", &two), None);
    }

    #[test]
    fn a_text_that_only_repeats_the_name_is_none() {
        for (path, text) in [
            ("core/chat_loaders.py", "Chat loaders."),
            ("core/chat_loaders.py", "core.chat_loaders"),
            ("core/chat_loaders.py", "The chat loader module."),
            ("shop/orders/__init__.py", "Orders package."),
            ("core/qdrant.py", "NOTE: The community keeps this file."),
        ] {
            assert_eq!(
                description(path, &format!("\"\"\"{text}\"\"\"\n")),
                None,
                "{text}"
            );
        }
        assert_eq!(
            description("core/auth.py", "\"\"\"auth\n\nChecks a password.\"\"\"\n").as_deref(),
            Some("Checks a password.")
        );
        assert_eq!(
            description("core/auth.py", "\"\"\"Loads a chat.\"\"\"\n").as_deref(),
            Some("Loads a chat.")
        );
    }
}
