//! The help texts (10a, 10b), exactly, with the name of the tool from its
//! one definition and the version of the tool.

use ikarita_model::NAME;

use super::args::Topic;

/// The help text of the topic, with LF at the end of each line.
#[must_use]
pub fn help(topic: Topic, version: &str) -> String {
    match topic {
        Topic::Tool => tool(version),
        Topic::Map => map(),
        Topic::Check => check(),
    }
}

fn tool(version: &str) -> String {
    format!(
        "\
{NAME} {version}: an always-current map of the architecture of a repository.

Usage: {NAME} <command> [options]

Commands:
  map                Write the map of the code to docs/{NAME}/
  check              Fail when docs/{NAME}/ is not the map of the code
  open [position]    Open the interactive map in the browser
  share [position]   Send a locked snapshot to a share service; print a link
  unshare <link>     Delete a shared link now
  skill              Install the skill that tells an agent how to use {NAME}
  hook <event>       Only for the git hooks that {NAME} installs

Options:
  -h, --help         Show this help; \"{NAME} <command> --help\" for a command
  --version          Show the version

Each command takes --json: one JSON document on standard output.
Exit codes: 0 success, 1 check found an old map, 2 an error.

Examples:
  {NAME} map                      write the map; commit docs/{NAME}/
  {NAME} map --json --dry-run     print the map data; write nothing
  {NAME} check                    in CI: fail when the map is old
  {NAME} open 'view=change'       see what changed since your last look
  {NAME} share --days 7           make a link that stops after 7 days
"
    )
}

fn map() -> String {
    format!(
        "\
Write the map of the code to docs/{NAME}/.

Usage: {NAME} map [--dry-run] [--json]

Reads the working folder of this git repository, also the changes that
are not committed. Writes one markdown page for each part and deletes the
pages of parts that no longer exist. The first map of a repository also
installs the git hooks of {NAME} and writes .github/workflows/{NAME}.yml.
Commit docs/{NAME}/ with the code. Never edit docs/{NAME}/ by hand.

Options:
  --dry-run   Write nothing; print what would change
  --json      Print the result and the map data as one JSON document
  -h, --help  Show this help

Exit codes: 0 the map is written or already current, 2 an error.

Examples:
  {NAME} map                      write the map
  {NAME} map --dry-run            see which pages would change
  {NAME} map --json --dry-run     the map data for an agent; writes nothing
"
    )
}

fn check() -> String {
    format!(
        "\
Fail when docs/{NAME}/ is not the map of the code.

Usage: {NAME} check [--json]

Makes the map of the working folder in memory and compares it with the
files in docs/{NAME}/, byte for byte. Writes nothing. CI runs it at each
push and each pull request.

Options:
  --json      Print the result as one JSON document
  -h, --help  Show this help

Exit codes: 0 the map is current, 1 the map is not current, 2 the check
could not run.

Examples:
  {NAME} check
  {NAME} check --json
"
    )
}
