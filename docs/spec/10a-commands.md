---
type: Spec
title: "ikarita v0 spec — the commands: the common rules"
description: "Specifies the rules that apply to each command of ikarita: the repository, git, input, network, standard output and standard error, colour, exit codes, the form of the JSON output, options and usage errors, help and version, time limits, and the position text that open and share take."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T16:49:46+09:00" }
---

This file is the first of five files on the commands of the tool. It
specifies the rules that each command obeys. The main users of the tool
are coding agents and git hooks, so each command runs with no question,
fails fast with a message that says what to do, and can print JSON.
`10b` and `10c` specify each command, with its help text; `10d` gives the
JSON results and all messages; `10e` gives the tests (links in "Related").
The hooks, the setup and the versions are in `11a`, `11b` and `11c`.

# The commands

The tool is one binary, `ikarita` (D55, D59, D62). The code defines the
name `ikarita` in one place; each text of this file that shows the name
is made from that one value (D30, D62).

| Command | What it does | Needs a repository | Network |
| --- | --- | --- | --- |
| `ikarita map` | Writes the committed map in `docs/ikarita/` (D57) | yes | no |
| `ikarita check` | Exits 1 when `docs/ikarita/` is not the map of the code (D57, D68) | yes | no |
| `ikarita open [position]` | Writes the interactive page and opens it in the browser (D57, D61) | yes | no |
| `ikarita comment` | Prints the text of a pull request comment; `--on` writes the CI job file that posts it on GitHub, and `--link` adds a link to a shared map (D1048, D1121, [37b](/spec/37b-comment-command.md)) | yes | only with `--link` (D1122) |
| `ikarita skill` | Installs the skill for the developer (D60) | no | no |
| `ikarita share [position]` | Sends a locked snapshot and prints a link (D82) | yes (not with `--list`) | yes (not with `--list`) |
| `ikarita unshare <link or identifier>` | Deletes a share now (D85) | no | yes |
| `ikarita hooks` | Makes the git hooks that git uses run ikarita; the only command that writes into a shared folder of hooks (D188, D189) | yes | no |
| `ikarita hook <event>` | Only for the hook scripts of ikarita | yes | no |

The binary also has `ikarita merge-driver <base> <current> <other>
<path>`, only for the merge setting of ikarita (11d): git runs it at a
merge. It is not in the help and not in the message of an unknown
command, takes its four arguments as they are (no option, no `--json`),
needs no repository, touches no hook, prints nothing, and exits 0 when
the file is merged, else 1 (a conflict for git); never another code, so
the driver command tells it from an older tool with no `merge-driver`
(`11b`, "The driver command").

`ikarita help hook` prints the help of `hook` and exits 0. The hook
scripts use it as a silent probe: an older tool with no `hook`
(0.1.0-alpha.1) gives a usage error there (exit 2), so the script runs
its own binary instead (`11b`, "The hook scripts"). Each version with
`hook` keeps this exit 0.

`share`, `unshare` and `comment --link` (D1122) are the only commands that
use the network (D59, D84). The page of `open` (the mode `local`) uses it only after a click on
its button `Share`, and only to send the locked map to its share service
(D192). There is no MCP server in v0 (D57).

# The repository

1. A command that needs a repository runs from any folder inside the
   working folder of a git repository, and works on the whole repository.
   The root is the output of `git rev-parse --show-toplevel` minus its last
   LF: in a second worktree, that worktree; inside a submodule, the submodule.
2. Each git call of a command runs as `git -C <root> …`, with the
   environment that the tool got, as git gave it (in a hook `GIT_DIR`,
   `GIT_INDEX_FILE` and the others stay; [Freshness: the hooks](/spec/11a-freshness-hooks.md)),
   and `LC_ALL=C`. Git reads a relative path of `GIT_DIR`,
   `GIT_WORK_TREE`, `GIT_OBJECT_DIRECTORY` and `GIT_COMMON_DIR` from the
   current folder, so the tool makes these four absolute from the current
   folder. Git reads a relative `GIT_INDEX_FILE` (`.git/index` in a hook)
   and `GIT_ALTERNATE_OBJECT_DIRECTORIES` from the top of the working
   folder, so they stay as they are. The rule, with one test for each
   variable with the real git: the tool sees the same files as
   `git ls-files` that the person runs in the same folder with the same
   environment. The tool reads git only with `git`.

   The tool looks for `git`, for `go` and for the program of the browser only in
   the folders of the `PATH` that are absolute and not in the repository of the
   current folder (D1082). In a linked worktree, the main working folder counts as the
   repository too. So a file `node_modules/.bin/git` never runs, also with
   `npm run`.

   A command that only reads never writes the index of the person: `git
   status` runs with `GIT_OPTIONAL_LOCKS=0`, and `git diff` with the
   working folder reads a temporary copy of the index that has the time of
   the index (git finds a change in the same second with it). Neither
   `GIT_OPTIONAL_LOCKS=0` nor `diff.autoRefreshIndex=false` is enough for
   `git diff`: with the first it still writes the index when a file has a
   new time and the same content, and with the second it names this file as
   changed. Tested with git 2.31.8 and 2.54.0. The hook `pre-commit` is a
   part of a commit, so its fast path can write the index.
3. Each path that a command prints, in text or in JSON, is relative to the
   root, with `/`, for example `docs/ikarita/README.md`. These paths are
   absolute: the page of `open`; the file of `open --out` in JSON; each
   path of `skill` and of its messages (`skill-foreign`, `skill-not-file`,
   `skill-write-failed`, `skill-outdated`); the record of shares
   (`shares-damaged`); a hook file outside the worktree
   (`hook-line-needed`, `hooks-not-installed`); the folder of the hooks
   in the JSON result of `hooks` when it is outside the worktree. In a
   line of text, a folder of hooks outside the worktree and inside the
   home folder is written `~/<path>` (`hooks-missing`, the result of
   `hooks`, D188).
4. Outside the working folder of a git repository (also in a bare
   repository and inside the `.git` folder), the command stops with the
   error `not-a-repository`, exit 2.
5. A place with a line is written `<path>:<line>`. A place whose line is
   null is written `<path>`, with no `:<line>`.
6. Each date in a line of text that a command prints is `YYYY-MM-DD`, in
   UTC. A JSON value keeps the form that its file gives.

## The version of git

Before its first other git call, a command that needs a repository runs
`git --version`:

- When `git` is not found on the `PATH`: the error `git-missing`, exit 2.
- The version is the first three numbers after `git version ` (for example
  `git version 2.39.5 (Apple Git-154)` is 2.39.5). When it is lower than
  2.31: the error `git-too-old`, exit 2. Git 2.31 is the first version
  with `--path-format=absolute`, which the tool uses
  ([The compared point](/spec/13a-compared-point.md)).
- When the text has no such numbers, the command goes on.

# Configuration and input

- There is no configuration file (D57). An option or an environment
  variable changes a rule. The tool reads no file of its own in the
  repository except the committed map, the CI job files and the block of
  ikarita in `AGENTS.md` and `CLAUDE.md` (D340), and no file in the home
  folder except its own data, its cache and the skill that it installed.
- Only these environment variables change what a command does: `PATH`,
  `HOME`, `TMPDIR`, `XDG_CACHE_HOME` and `XDG_DATA_HOME` (Linux),
  `NO_COLOR` and `TERM` (colour), `CI` and `GITHUB_ACTIONS` (the hooks,
  below), `IKARITA_SHARE_SERVICE` (D87), `IKARITA_NO_SKILL` (D327),
  `IKARITA_NO_AGENTS` (D340), `IKARITA_BASE` and `IKARITA_DESCRIPTIONS`
  of `check` (D342, D343), the proxy variables of `share`
  and `unshare` ([Sharing: the commands](/spec/14c-share-commands.md)),
  `GITHUB_BASE_REF` of `comment` (the branch in its command),
  and the variables of git, which git reads (item 2 above). The page
  Settings and files of the Docs lists each one (39a).
- A command never asks a question and never reads standard input. It
  never waits for a person. So a command that is given all its arguments
  always runs to its end, in a terminal, in a hook, in CI and for an agent.
- A repository **uses ikarita** when `docs/ikarita/README.md` exists and
  has the key `x-ikarita-format`. In it, `map`, `check`, `open` and
  `share` first repair the setup (the git hooks of ikarita and the merge
  setting, D70), then check that the hooks call `ikarita hook`. When a
  hook does not, `map` and `check` print the one short line
  `hooks-missing` at each run, which names `ikarita hooks` (D121, D188);
  `open` and `share` print nothing about it. `ikarita hooks` prints the
  exact line to add for each event (`hook-line-needed`). `map --dry-run`
  does only the check; `hook`, `skill`, `unshare` and `share --list` do
  neither. A failure of the repair is a warning. The steps and the lines are in
  [Freshness: the setup](/spec/11b-freshness-setup.md).
- When `CI` or `GITHUB_ACTIONS` is `true`, no command repairs or checks
  the hooks: a CI clone is thrown away, and CI is the guard (D68, D121).

# Standard output and standard error

- **Standard output** holds the result only: the lines of the result in
  text, or one JSON document with `--json`.
- **Standard error** holds each error, warning and note. Each line of an
  error, a warning or a note starts with `ikarita: `. A line of the result
  never starts with `ikarita: `.
- Standard error has the same lines with and without `--json`. So a
  person sees the same messages, and an agent reads only standard output.
- **An error** is one line: what happened, and what to do, in one or two
  short sentences in plain words. After it, a command can print detail
  lines, each with two spaces at the start: the standard error of `go`
  or `git`, at most 20 lines, then `  … <n> more lines` when there
  are more. A warning is one line, and the command goes on.
- **Escapes.** In each line on standard error, each `message` and detail
  of JSON and each path of a line of the text output, the C0 and C1
  controls, DEL, U+2028, U+2029, U+061C, U+200E, U+200F, U+202A–U+202E and
  U+2066–U+2069 are their escape of Rust's `char::escape_debug` (`\n`,
  `\t`, `\u{1b}`, `\u{202e}`). Each other character stays; a detail line
  keeps its tabs. A path in another JSON value is exact.
- The exact text of each message is in
  [The commands: JSON and messages](/spec/10d-commands-output.md). The
  messages are in English. A number has no separator of thousands.
- When standard output is closed (for example by `| head`), the command
  stops with no message and exit 2, after the work that it already did.
  A standard output that is `/dev/null`, or that is closed at the start
  (`>&-`), is one that nobody reads: the command does its work, and its
  exit code is the answer (D1102).

## Colour

- A stream gets colour only when it is a terminal, `NO_COLOR` is not set
  or is empty, and `TERM` is not `dumb`. Each stream is tested on its own.
  The tests compare the text with no colour.
- The colours: the `ikarita:` of an error in red, the `ikarita:` of a
  warning in yellow, and the group word of a line of `check` in red. No
  other text has colour. JSON never has colour.

# Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The command did its work. `check`: the map is current, and with a base each changed part has a description (or the mode is `warn`). `hooks`: each hook calls `ikarita hook`. `open`: also when the browser could not be opened. `unshare`: also when the share already stopped. Each `--help` and `--version`. |
| 1 | `check`: the committed map is not the map of the code (D68), or with a base a changed part has no description and the mode is `fail` (D342). `hooks`: a hook still does not call `ikarita hook`, and the command printed the line to add (D188). No other command. |
| 2 | The command could not do its work: a wrong argument, not a git repository, git missing or too old, a reader error, a file that cannot be written, a network error of `share` or `unshare`. |
| 128 + n | The command was stopped by the signal n (130 for `SIGINT`, 143 for `SIGTERM`). It prints nothing more and no JSON. |

`hook` always exits 0 (D73). `check` exits 2, not 1, when it cannot make
the map of the code: then it does not know if the map is current.

# JSON output

Each command takes `--json` (D57), also `hook`.

1. With `--json`, standard output holds exactly one JSON document, for a
   success and for an error (also a usage error, when `--json` is anywhere
   in the arguments). It holds nothing else.
2. The document is one object with exactly one key. For a success, the key
   is the result of the command: `map`, `check`, `open`, `skill`, `share`,
   `shares` (`share --list`), `unshare` or `hook`. For an error, the key
   is `error`. Two exceptions: `skill` has independent targets, so it
   gives its result also when one target fails, with exit 2
   ([The skill](/spec/15-skill.md)); `hook` always gives its result, and
   its failure is an item of `warnings`.
3. The error object is the same for each command:

```json
{
  "error": {
    "code": "read-failed",
    "message": "src/lib.rs cannot be read (Permission denied). Check the file and its permissions, then run the command again.",
    "details": []
  }
}
```

- `code` is a stable code in lowercase words joined with `-`. The codes
  are in the table of messages. A code never changes its meaning; a new
  case gets a new code.
- `message` is the first line of the error on standard error, without
  `ikarita: `. `details`: the detail lines, without their two spaces.
- Each result object has the key `warnings`: a list of `{ "code",
  "message" }`, one for each line of a warning or a note (a note too) on
  standard error, in the order of the lines; `[]` when there are none.
- The form of the bytes is the form of
  [The map data](/spec/02c-map-data.md) ("Order and form"): UTF-8, two
  spaces of indent for each level, the keys in the fixed order of their
  listing, each key always present (null or `[]` when empty), field names
  in camelCase, LF line ends, and one LF at the end. A document inside a
  result (the map data) is written with the same rules at its depth.

# Options and usage errors

- The options of a command come after the name of the command, in any
  order, before or after its argument. An option with a value takes it as
  `--since HEAD~1` or `--since=HEAD~1`. After `--`, each word is an
  argument, also when it starts with `-`. The only short option is `-h`,
  the same as `--help`.
- Each of these is a usage error, code `usage`, exit 2, with a message
  that names the problem and the way to see the help: an unknown command,
  an unknown option, an option that is given two times, an option that
  needs a value and has none, an argument that is missing, one argument
  too many, and two options that cannot go together. The exact texts are
  in the table of messages.
- The tool checks the arguments before it runs git or reads a file. So a
  usage error is fast and changes nothing.

# Help and version

- `ikarita --help`, `ikarita -h`, `ikarita help` and `ikarita` with no
  argument print the help of the tool on standard output and exit 0.
- `ikarita <command> --help` and `ikarita help <command>` print the help
  of that command and exit 0. `--help` wins over each other argument,
  also a wrong one. The help is never JSON.
- Each help ends with examples that a person or an agent can copy.
- `ikarita --version` prints `ikarita <version>` and LF, for example
  `ikarita 0.1.0`, and exits 0. The version is the version of the crate
  `ikarita`; each place that this spec calls "the version of the tool" is
  this text after `ikarita `.
- Each line of a help text has at most 78 characters. The help of each
  command is in [The commands: map and check](/spec/10b-commands-map-check.md)
  and [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md).
- The help of the tool lists only the commands that the binary has: the
  lines of a command (under `Commands:` and `Examples:`) come with its
  build step ([The build order](/spec/16c-build-order.md)). The message of
  an unknown command names the same commands, except `hook`. The test of
  the help compares the output with the texts of the spec, byte for byte,
  with the version `0.1.0`, without the lines of each command whose
  `ikarita help <command>` is a usage error.

The help of the tool, exactly:

```text
ikarita 0.1.0: an always-current map of the architecture of a repository.

Usage: ikarita <command> [options]

Commands:
  map                Write the map of the code to docs/ikarita/
  check              Fail when docs/ikarita/ is not the map of the code
  open [position]    Open the interactive map in the browser
  describe <part>    Write the description of a part in the description file
  comment            Print the text of a pull request comment
  share [position]   Send a locked snapshot to a share service; print a link
  unshare <link>     Delete a shared link now
  skill              Install the skill that tells an agent how to use ikarita
  hooks              Add the git hooks of ikarita where git looks for hooks
  hook <event>       Only for the git hooks that ikarita installs

Options:
  -h, --help         Show this help; "ikarita <command> --help" for a command
  --version          Show the version

Each command takes --json: one JSON document on standard output.
Exit codes: 0 success, 1 check found an old map or a changed part that
needs a description, or hooks found a hook that you must change, 2 an error.

Examples:
  ikarita map                      write the map; commit docs/ikarita/
  ikarita map --json --dry-run     print the map data; write nothing
  ikarita check                    in CI: fail when the map is old
  ikarita open 'view=change'       see what changed since your last look
  ikarita describe --stale         list the texts older than their code
  ikarita comment --since main     what a branch changes, and what uses it
  ikarita share --days 7           make a link that stops after 7 days
```

# The position text

`open [position]` and `share [position]` take the position text of
[The position](/spec/12f-page-position-keys.md) (D81): the text after `#`
in the address of the map (D192), which "Share position" also puts in the
link that it copies (D168), for example
`view=impact&open=crate:shop-api&sel=module:shop-api::auth`. A person
puts it in single quotes, because of `&`.

The command checks it strictly, so that a mistake is found at once and not
in the browser:

1. Remove one `#` at the start, if there is one. The empty text is home.
2. Split at `&`. Each item must have `=`, its key must be `view`, `open`,
   `sel` or `follow`, and no key can be two times. `follow` cannot be
   together with `sel` or `view` (D852). Decode each value as the page
   does (`%XX`; never `+` to a space). It must be valid UTF-8.
3. The value of `view` must be `structure`, `change` or `impact`.
4. After the map is made: the value of `open` (when not empty) and of
   `sel` must be the stable name of a part of the map of now, or of a part
   that the change data shows as removed. The value of `follow` must be the
   label of an address that the map can follow
   ([35a](/spec/35a-follow-one-address.md)).
5. The start position of the page is the canonical text of this position
   (the keys in the order `view`, `open`, `sel`, `follow`, each value encoded as the
   page writes it), with the keys that have their default left out.

A position that fails a step stops the command with the error
`bad-position`, exit 2, before the command writes a page or sends a
request. The `<reason>` of the message is one of: `the item '<item>' has
no '='`, `'<key>' is not a key of a position (view, open, sel, commit, follow)`, `the key
'<key>' is two times`, `the value of <key> is not valid UTF-8`, `'<value>'
is not a view (structure, change, impact)`, `<name> is not a part of this map`,
`'follow' cannot be together with 'sel' or 'view'`, `'commit' needs 'view=change'`, `<label> is not an
address that this map can follow`.

# Time limits

A command has no time limit of its own. Each outside call has one:

| Call | Limit | File that owns it |
| --- | --- | --- |
| each run of `go` | 60 seconds, then `CommandFailed` | [The command runner](/spec/03e-command-runner.md) |
| each call of `git` | 60 seconds, then the error `git-failed`, except the calls of the age of a description | this file; [Freshness: the hooks](/spec/11a-freshness-hooks.md) |
| each call of `git` for the age of a description | 10 seconds; the age is then not known | [The age of a description](/spec/13b-description-age.md) |
| the lock of the looks | 2 seconds | [The compared point](/spec/13a-compared-point.md) |
| the program that opens the browser | 5 seconds | [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md) |
| each request of `share` and `unshare` | 10 seconds to connect, 60 seconds in all | [Sharing: the commands](/spec/14c-share-commands.md) |

# No partial map

No command leaves a partial map (D59):

- `map` and the hook make the whole map in memory before they write a
  file. A reader error, a usage error, a git error or an older tool stops
  the command before the first write, and `docs/ikarita/` stays as it was.
- `map` writes the new bytes of each map file to a temporary file first
  (the names of [The committed map](/spec/09a-committed-map.md)). When one
  of these writes fails, it deletes the temporary files and stops: no map
  file changed. Only then it renames the temporary files and deletes the
  old pages. A failure of a rename stops the command; the next `map`
  repairs the folder, and `check` reports it until then.
- `check` and `open` never write in `docs/ikarita/`.
- On `SIGINT`, `SIGTERM` and `SIGHUP`, the tool kills the process group
  of each child that runs ([The command runner](/spec/03e-command-runner.md)),
  deletes its temporary files and folders, and exits 128 + n. A signal
  during the renames and the deletes waits until they end: the folder is
  the old map or the new map, never a mix.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D30, D55, D59, D60, D61, D62, D82, D85 | The commands (D30, D62: the name in one place) |
| D57 | The commands; Configuration and input; JSON output |
| D59, D84 | The commands (network); No partial map |
| D68, D73 | Exit codes (D73: `hook`) |
| D68, D70, D87, D121 | Configuration and input (the hooks, the repair of the setup; CI; `IKARITA_SHARE_SERVICE`) |
| D81 | The position text |
| D168 | The position text (the word `Share position`) |
| D192 | The commands (the network of the page of `open`); The position text |
| D188, D189, D190 | The commands (`hooks`); The repository (the folder as `~/<path>`); Configuration and input (the one short line); Exit codes (`hooks`) |
| D327, D340, D342, D343 | Configuration and input (the variables; the files that the tool reads); Exit codes (`check`) |

# Related

- [The commands: map and check](/spec/10b-commands-map-check.md)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [The commands: tests](/spec/10e-commands-tests.md)
- [The map data](/spec/02c-map-data.md)
- [The command runner](/spec/03e-command-runner.md)
- [The committed map](/spec/09a-committed-map.md)
- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
- [The position](/spec/12f-page-position-keys.md)
- [The compared point](/spec/13a-compared-point.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [The skill](/spec/15-skill.md)
