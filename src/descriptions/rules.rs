//! The line that says how to describe a part (29b, D519): the command, with
//! the path of the part as one word of a shell.

use ikarita_model::{Map, NAME, Part};

use crate::description_file::argument_of;

/// The command that writes the description of the part, with its path, or
/// its stable name when the path is not only its own.
#[must_use]
pub fn rule_of(map: &Map, part: &Part) -> String {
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
    use super::shell_word;

    #[test]
    fn a_path_is_one_word_of_the_command() {
        assert_eq!(shell_word("src/a-b.ts"), "src/a-b.ts");
        assert_eq!(shell_word("app/[id]/page.tsx"), "'app/[id]/page.tsx'");
        assert_eq!(shell_word("$(x) y"), "'$(x) y'");
        assert_eq!(shell_word("it's"), "'it'\\''s'");
    }
}
