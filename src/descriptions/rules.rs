//! Where and how to write the description of a part, in one short
//! sentence for each kind of each reader (D328, `15`). The skill gives
//! the whole rule of each language.

use std::io::Read as _;
use std::path::Path;

use ikarita_model::{Map, NAME, Part};
use ikarita_reader_js::{Top, top_of};

use crate::description_file::argument_of;

/// The most bytes of a component file that the rule reads: the limit of
/// the reader (19a).
const READ: u64 = 4 << 20;

/// The place of the description of a component file part in the working
/// folder (D382), or `None` for another part or a file that cannot be
/// read.
#[must_use]
pub fn component_top(root: &Path, part: &Part) -> Option<Top> {
    if part.kind.as_str() != "js-file" {
        return None;
    }
    let path = &part.code.path;
    let mut bytes = Vec::new();
    std::fs::File::open(root.join(path))
        .and_then(|file| file.take(READ).read_to_end(&mut bytes))
        .ok()?;
    top_of(path, std::str::from_utf8(&bytes).ok()?)
}

/// The rule of the part: where its description goes, in the comment form
/// of its language, as one sentence. A JavaScript or TypeScript part
/// follows the template of `<name>.toml` (D352, D354); a component file
/// names its script block, or an HTML comment when it has none (D382).
#[must_use]
pub fn rule_of(part: &Part, top: Option<Top>) -> String {
    let settings = crate::messages::settings_file();
    let extension = part.code.path.rsplit_once('.').map(|(_, end)| end);
    if part.kind.as_str() == "js-file" {
        match (extension, top) {
            (Some("astro"), _) => {
                return format!("Write it at the top of its --- block, as {settings} says.");
            }
            (Some("vue" | "svelte"), Some(Top::Html)) => {
                return "Write it in an HTML comment on the first line of the file.".to_owned();
            }
            (Some("vue" | "svelte"), _) => {
                return format!(
                    "Write it at the top of its first <script> block, as {settings} says."
                );
            }
            _ => {}
        }
    }
    match part.kind.as_str() {
        "crate" => "Write a //! comment at the top of the file, or a description in its Cargo.toml.".to_owned(),
        "module" if part.span.is_some() => "Write a //! comment at the top of the module.".to_owned(),
        "module" | "binary" => "Write a //! comment at the top of the file.".to_owned(),
        "go-package" => "Write a comment that starts with \"// Package <name>\" directly above the package line, in one file of the package (best doc.go).".to_owned(),
        "go-module" => "Write the package comment of the Go package in the folder of go.mod (best in doc.go).".to_owned(),
        "js-app" if part.code.path.rsplit('/').next() == Some("package.json") => format!(
            "Write a \"description\" in the package.json, or write it at the top of its entry file, as {settings} says."
        ),
        "js-app" => format!("Write it at the top of its entry file, as {settings} says."),
        "js-file" => format!("Write it at the top of the file, as {settings} says."),
        // The Ruby lines of D354 (27b): one form for each template.
        "ruby-file" => "Write a # comment directly above its class or module.".to_owned(),
        "ruby-folder" => "Write a # comment directly above the module of the file with the name of the folder and .rb.".to_owned(),
        "ruby-app" => match part.code.path.rsplit('/').next() {
            Some(name) if name.ends_with(".gemspec") => format!("Write the summary in {name}."),
            Some("application.rb") => "Write a # comment directly above the module of the app in config/application.rb.".to_owned(),
            Some("config.ru") => "Write a # comment at the top of config.ru, with an empty line after it.".to_owned(),
            _ => "Write a # comment directly above the class or module of its entry file.".to_owned(),
        },
        _ => "Write the doc comment of its language at the top of the file.".to_owned(),
    }
}

/// The rule of a part when the descriptions are in the description file
/// (29b, D519): the command that writes its entry, with the path of the
/// part, or its stable name when the path is not only its own.
#[must_use]
pub fn file_rule(map: &Map, part: &Part) -> String {
    format!(
        "Run: {NAME} describe {} \"<what it does>\" --by <you>",
        shell_word(argument_of(map, part))
    )
}

/// A word of a command as a shell reads it: in single quotes unless each
/// character is safe.
fn shell_word(text: &str) -> String {
    let safe = |c: char| c.is_ascii_alphanumeric() || "_-./:@+,%=".contains(c);
    if !text.is_empty() && !text.starts_with('-') && text.chars().all(safe) {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use ikarita_model::{Form, Kind, Part, PartKind, Place, Role, StableName};
    use ikarita_reader_ruby::{RUBY_APP, RUBY_FILE};

    use super::{rule_of, shell_word};

    fn part(kind: &PartKind, path: &str) -> Part {
        Part {
            name: StableName::from_text(&format!("{}:x", kind.value)),
            kind: Kind::from(kind),
            role: Role::Inside,
            form: Form::Plain,
            word: String::new(),
            label: "x".to_owned(),
            parent: None,
            outputs: Vec::new(),
            description: None,
            facts: Vec::new(),
            tags: Vec::new(),
            entry_points: Vec::new(),
            pages: Vec::new(),
            code: Place::file(path),
            span: None,
            files: Vec::new(),
        }
    }

    #[test]
    fn a_path_is_one_word_of_the_command() {
        assert_eq!(shell_word("src/a-b.ts"), "src/a-b.ts");
        assert_eq!(shell_word("app/[id]/page.tsx"), "'app/[id]/page.tsx'");
        assert_eq!(shell_word("$(x) y"), "'$(x) y'");
        assert_eq!(shell_word("it's"), "'it'\\''s'");
    }

    #[test]
    fn the_rules_of_the_ruby_parts() {
        assert_eq!(
            rule_of(&part(&RUBY_FILE, "app/models/order.rb"), None),
            "Write a # comment directly above its class or module."
        );
        assert_eq!(
            rule_of(&part(&RUBY_APP, "gems/auth/auth.gemspec"), None),
            "Write the summary in auth.gemspec."
        );
        assert_eq!(
            rule_of(&part(&RUBY_APP, "config/application.rb"), None),
            "Write a # comment directly above the module of the app in config/application.rb."
        );
        assert!(rule_of(&part(&RUBY_APP, "config.ru"), None).contains("config.ru"));
    }
}
