//! The help of `template` (23a, D358).

use ikarita_model::NAME;

pub(super) fn template() -> String {
    format!(
        "\
Choose the description template: the form of the comment that agents
write at the top of each file. {NAME} saves it in {NAME}.toml.

Usage: {NAME} template [doc | plain | custom --text <text>] [--json]

In a terminal, with no name: opens the template view of the map in the
browser, from a server on 127.0.0.1, and waits. Choose a template, click
Save, then stop the server with Ctrl+C. Commit {NAME}.toml.

With a name, for agents and scripts: writes {NAME}.toml at once. With no
name and no terminal: prints the template of {NAME}.toml.

The templates of TypeScript and JavaScript files (Rust keeps //! and Go
keeps // Package <name>):
  doc     /** @file <description> */, in three lines
  plain   // <description>
  custom  your comment, with {{description}} exactly one time

Before a template, a changed part with no description is only counted.
After it, each commit names the part, and \"{NAME} check\" in CI fails.

Options:
  --text <text>  The text of the template custom
  --json         Print the result as one JSON document
  -h, --help     Show this help

Exit codes: 0 success, 2 an error.

Examples:
  {NAME} template
  {NAME} template doc
  {NAME} template custom --text '// Team: web. {{description}}'
"
    )
}
