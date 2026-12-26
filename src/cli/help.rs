//! The help texts (10a, 10b), exactly, with the name of the tool from its
//! one definition and the version of the tool. The commands and the texts
//! of the setup come from the one listing of this version.

use ikarita_model::NAME;

use super::args::Topic;
use super::listing::{command_lines, example_lines, has_setup};

mod comment;
mod describe;

/// The help text of the topic, with LF at the end of each line.
#[must_use]
pub fn help(topic: Topic, version: &str) -> String {
    match topic {
        Topic::Tool => tool(version),
        Topic::Map => map(),
        Topic::Check => check(),
        Topic::Open => open(),
        Topic::Describe => describe::describe(),
        Topic::Comment => comment::comment(),
        Topic::Share => share(),
        Topic::Unshare => unshare(),
        Topic::Skill => skill(),
        Topic::Hooks => hooks(),
        Topic::Hook => hook(),
    }
}

fn hooks() -> String {
    format!(
        "\
Add the git hooks of {NAME} where git looks for hooks, so that the map
updates at each commit.

Usage: {NAME} hooks [--json]

Without core.hooksPath, git uses .git/hooks of this clone, and {NAME}
writes its hooks there by itself. With core.hooksPath, git uses the
folder that the setting names, and {NAME} writes there only when you run
this command:

- A folder outside this repository, for example ~/.githooks for all your
  repositories: it writes the four hooks of {NAME} there. A hook that is
  already there moves to before-{NAME}/ in that folder and still runs.
  In a repository with no map of {NAME}, the hooks do nothing.
- A folder inside this repository, or a hook manager (husky, lefthook,
  the pre-commit framework): it writes nothing. It prints the line to add
  to each hook. Add it in a commit that a person reviews.

A second run changes nothing. To remove the hooks, delete each hook file
whose second line starts with \"# Written by {NAME}\", then move each file
of before-{NAME}/ back to its place.

Options:
  --json      Print the result as one JSON document
  -h, --help  Show this help

Exit codes: 0 each hook runs {NAME}, 1 add the lines that it printed,
2 an error.

Examples:
  {NAME} hooks
  {NAME} hooks --json
"
    )
}

fn hook() -> String {
    format!(
        "\
Only for the git hooks that {NAME} installs. Do not run it yourself.

Usage: {NAME} hook <event> [arguments of git] [--json]

Events: pre-commit, pre-merge-commit, post-commit, post-merge.
It always exits 0, so it never stops a commit. To write the map yourself,
run \"{NAME} map\".

After a merge, a cherry-pick or a revert, the hook can replace the new
commit with the same commit plus the map. To undo that merge or pick,
reset to ORIG_HEAD (after a merge) or, right after it, to HEAD@{{2}}.
HEAD@{{1}} is the replaced commit, not the commit before. The reflog entry
names the commit to reset to.
"
    )
}

fn tool(version: &str) -> String {
    let commands = command_lines();
    let examples = example_lines();
    format!(
        "\
{NAME} {version}: an always-current map of the architecture of a repository.

Usage: {NAME} <command> [options]

Commands:
{commands}
Options:
  -h, --help         Show this help; \"{NAME} <command> --help\" for a command
  --version          Show the version

Each command takes --json: one JSON document on standard output.
Exit codes: 0 success, 1 check found an old map or a changed part that
needs a description, or hooks found a hook that you must change, 2 an error.

Examples:
{examples}"
    )
}

fn map() -> String {
    let setup = if has_setup() {
        format!(
            "The first map of a repository also installs the git hooks of {NAME},\nwrites .github/workflows/{NAME}.yml and, when ~/.claude or ~/.agents is\nthere, the skill for agents. Each map updates an older skill of {NAME}.\n\n"
        )
    } else {
        String::new()
    };
    let upper = NAME.to_ascii_uppercase();
    format!(
        "\
Write the map of the code to docs/{NAME}/.

Usage: {NAME} map [--dry-run] [--no-skill] [--no-agents] [--json]

Reads the working folder of this git repository, also the changes that
are not committed. Writes one markdown page for each part and deletes the
pages of parts that no longer exist. Commit docs/{NAME}/ with the code.
Never edit docs/{NAME}/ by hand.

Each map keeps the block of {NAME} in AGENTS.md current (the rules for
agents), and names each changed part with no description. An entry of a
description file follows its part when git renames the file.

{setup}Options:
  --dry-run    Write nothing; print what would change
  --no-skill   Do not install or update the skill (or {upper}_NO_SKILL=1)
  --no-agents  Do not write the block in AGENTS.md (or {upper}_NO_AGENTS=1)
  --json       Print the result and the map data as one JSON document
  -h, --help   Show this help

Exit codes: 0 the map is written or already current, 2 an error.

Examples:
  {NAME} map                      write the map
  {NAME} map --dry-run            see which pages would change
  {NAME} map --json --dry-run     the map data for an agent; writes nothing
"
    )
}

fn check() -> String {
    let upper = NAME.to_ascii_uppercase();
    format!(
        "\
Fail when docs/{NAME}/ is not the map of the code, and name each changed
part with no description.

Usage: {NAME} check [--base <commit>] [--descriptions <fail|warn>] [--json]

Makes the map of the working folder in memory and compares it with the
files in docs/{NAME}/, byte for byte. With a base commit, it also names
each part that changed since that commit and has no description. That is
a warning. It fails when {NAME}.toml has \"required = true\" under
[descriptions]. Writes nothing. Run it in CI at each push and each pull
request: the CI job file of {NAME} gives the base.

Options:
  --base <commit>        The commit before the change (or {upper}_BASE)
  --descriptions <mode>  fail or warn on a changed part with no description,
                         whatever {NAME}.toml says (or the variable
                         {upper}_DESCRIPTIONS)
  --json                 Print the result as one JSON document
  -h, --help             Show this help

Exit codes: 0 the map is current, 1 the map is not current or a changed
part needs a description, 2 the check could not run.

Examples:
  {NAME} check
  {NAME} check --base origin/main
  {NAME} check --json
"
    )
}

fn open() -> String {
    format!(
        "\
Open the interactive map of the working folder in the browser.

Usage: {NAME} open [position] [--since <revision>] [--out <file>]
                    [--service <address>] [--json]

Makes one page that holds everything, also the changes that are not
committed, and opens it. A server on 127.0.0.1 sends the page, so the page
can list the commits and save the descriptions that you edit. In a
terminal, the command waits; stop it with Ctrl+C. With --json, or with no
terminal, the command returns, and the server stops by itself 30 minutes
after the last page closed. When it cannot start or no browser asks for
the page in 10 seconds, the page is a file in the cache folder of the
user. The change view compares with your last look, or with --since. The
page uses the network only after a click on Share: then it locks the map
and sends only the locked map to the share service.

Arguments:
  position             Where the page starts: the text after # in the
                       address of the map, for example
                       'view=impact&open=crate:shop-api'

Options:
  --since <revision>   Compare with this commit (a branch, a tag, HEAD~3)
  --out <file>         Write the page to this file to share it; no browser.
                       The page in the file is not locked and has no Share.
  --service <address>  The share service of Share (default:
                       https://{NAME}.dev, or the variable
                       {variable})
  --json               Print the result as one JSON document
  -h, --help           Show this help

Exit codes: 0 the page is written (also when no browser opens) or the
server stopped, 2 an error.

Examples:
  {NAME} open
  {NAME} open 'view=change' --since main
  {NAME} open --since HEAD        only the changes that are not committed
  {NAME} open --out map.html      a file to put on a host or to send
",
        variable = crate::sharing::address::service_variable()
    )
}

fn share() -> String {
    format!(
        "\
Send a locked snapshot of the map to a share service and print a link.

Usage: {NAME} share [position] [--days <n>] [--service <address>]
                     [--since <revision>] [--json]
       {NAME} share --list [--json]

The snapshot is the map of \"{NAME} open\" without the files that are in no
commit; only new code with its own box and a new manifest stay. It never
holds the text of a file. It is locked on this computer, and the key is
only in the link. Each person who has the complete link can open the map
until the link stops.

Arguments:
  position              Where the link opens: the text after # in the
                        address of the map

Options:
  --days <n>            The link stops after n days, 1 to 90 (default: 30)
  --service <address>   The share service (default: https://{NAME}.dev,
                        or the variable {variable})
  --since <revision>    Compare with this commit in the change view
  --list                List the shares of this computer that did not stop
  --json                Print the result as one JSON document
  -h, --help            Show this help

Exit codes: 0 the link is made, 2 an error (nothing was shared).

Examples:
  {NAME} share
  {NAME} share 'view=impact&open=crate:shop-api' --days 7
  {NAME} share --list
",
        variable = crate::sharing::address::service_variable()
    )
}

fn unshare() -> String {
    format!(
        "\
Delete a shared link now.

Usage: {NAME} unshare <link or identifier> [--json]

Only the computer that made a share has its delete key. It needs no git
repository.

Options:
  --json      Print the result as one JSON document
  -h, --help  Show this help

Exit codes: 0 the share is deleted or already stopped, 2 an error.

Examples:
  {NAME} unshare 3q2-7wAAAAC-ASNFZ4mrzQ
  {NAME} unshare 'https://{NAME}.dev/s/3q2-7wAAAAC-ASNFZ4mrzQ#k=...'
"
    )
}

fn skill() -> String {
    format!(
        "\
Install the skill that tells an agent how to use {NAME}.

Usage: {NAME} skill [--dir <folder>] [--print] [--json]

Writes the skill text inside this binary, one time for you, not for each
repository: to ~/.claude/skills/{NAME}/SKILL.md when ~/.claude exists,
and to ~/.agents/skills/{NAME}/SKILL.md. It replaces only a skill that
{NAME} installed. It needs no git repository.

Options:
  --dir <folder>   Write only <folder>/{NAME}/SKILL.md
  --print          Print the skill text; install nothing
  --json           Print the result as one JSON document
  -h, --help       Show this help

Exit codes: 0 the skill is installed or already current, 2 an error.

Examples:
  {NAME} skill
  {NAME} skill --dir ~/.config/example-tool/skills
  {NAME} skill --print
"
    )
}
