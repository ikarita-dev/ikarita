//! The task `docs --write` (39a): the page Commands of the Docs shows the
//! help of each command word for word, so this task writes it there from
//! the program. The test `tests/site.rs` fails when the page is old.

use std::path::Path;
use std::process::Command;

use ikarita_model::NAME;

use crate::error::Error;

/// The page with the help of each command, from the root.
const PAGE: &str = "share-service/site/docs/commands.html";

/// The start of a block of help; the command and `"><code>` come after it.
const START: &str = " aria-label=\"The help of {{NAME}}";

/// The end of a block.
const END: &str = "</code></pre>";

/// The help as a source of the site holds it: escaped for HTML, with the
/// tokens of the name and the version.
fn source_form(help: &str, version: &str) -> String {
    help.trim_end()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace(&format!("{NAME} {version}"), "{{NAME}} {{VERSION}}")
        .replace(&NAME.to_ascii_uppercase(), "{{NAME_UPPER}}")
        .replace(NAME, "{{NAME}}")
}

/// The page with each block replaced by the help of its command. `help`
/// gives the help of a command, and of the tool for an empty name.
fn page_with(
    page: &str,
    version: &str,
    help: impl Fn(&str) -> Result<String, Error>,
) -> Result<String, Error> {
    let mut text = String::new();
    let mut rest = page;
    while let Some(at) = rest.find(START) {
        let (before, block) = rest.split_at(at + START.len());
        let Some(((command, _), end)) = block.split_once("\"><code>").zip(block.find(END)) else {
            break;
        };
        text.push_str(before);
        text.push_str(command);
        text.push_str("\"><code>");
        text.push_str(&source_form(&help(command.trim())?, version));
        rest = &block[end..];
    }
    text.push_str(rest);
    Ok(text)
}

/// The help of a command, from the program of this checkout.
fn help(root: &Path, command: &str) -> Result<String, Error> {
    let failed = |detail: String| Error::Program {
        program: format!("{NAME} {command} --help"),
        detail,
    };
    let ran = Command::new("cargo")
        .args(["run", "--quiet", "--locked", "--bin", NAME, "--"])
        .args((!command.is_empty()).then_some(command))
        .arg("--help")
        .current_dir(root)
        .output()
        .map_err(|error| failed(error.to_string()))?;
    if !ran.status.success() {
        return Err(failed(String::from_utf8_lossy(&ran.stderr).into_owned()));
    }
    String::from_utf8(ran.stdout).map_err(|error| failed(error.to_string()))
}

/// `cargo xtask docs --write`: writes the help of each command into the
/// page Commands.
pub fn write(root: &Path) -> Result<Vec<String>, Error> {
    let path = root.join(PAGE);
    let page = std::fs::read_to_string(&path).map_err(|source| Error::Read {
        path: path.clone(),
        source,
    })?;
    let text = page_with(&page, crate::view::VERSION, |command| help(root, command))?;
    std::fs::write(&path, text).map_err(|source| Error::Write { path, source })?;
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::page_with;
    use ikarita_model::NAME;

    #[test]
    fn each_block_gets_the_help_of_its_command_and_the_text_around_it_stays() {
        let block = |command: &str, text: &str| {
            format!(
                "<p>a</p>\n<pre aria-label=\"The help of {{{{NAME}}}}{command}\"><code>{text}</code></pre>\n"
            )
        };
        let page = format!(
            "{}{}<p>end</p>",
            block("", "old"),
            block(" map", "old\nold")
        );
        let help = |command: &str| {
            Ok(match command {
                "" => format!("{NAME} 1.2.3: a map\n"),
                _ => format!(
                    "{}_NO_SKILL <{command}> & {NAME}\n",
                    NAME.to_ascii_uppercase()
                ),
            })
        };
        let expected = format!(
            "{}{}<p>end</p>",
            block("", "{{NAME}} {{VERSION}}: a map"),
            block(" map", "{{NAME_UPPER}}_NO_SKILL &lt;map&gt; &amp; {{NAME}}")
        );
        assert_eq!(page_with(&page, "1.2.3", help).expect("the page"), expected);
    }
}
