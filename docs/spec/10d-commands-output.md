---
type: Spec
title: "ikarita v0 spec — the commands: JSON and messages"
description: "Specifies the JSON result of ikarita map, check, open, hooks, skill and describe field by field, and the table of each error, warning and note of each command and of the hook, with its code, exact text and exit code."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T22:50:42+09:00" }
---

This file is the fourth of five files on the commands. It gives the JSON
result of `map`, `check`, `open`, `hooks` and `skill`, and the table of
all messages. The tests are in [The commands: tests](/spec/10e-commands-tests.md).
The form of each JSON document (one object with one key, the error
object, `warnings`, the bytes) is in [The commands: the common rules](/spec/10a-commands.md).
The results of `share`, `share --list` and `unshare` are in
[Sharing: the commands](/spec/14c-share-commands.md).

# The JSON results

Each listing gives the keys in their order. The examples are the bytes,
shortened only where `…` stands.

## map

```text
map { dryRun, first, folder, files: [FileAction], counts, setup: [SetupAction],
      hooks, hooksMissing: [string], resolvedConflicts, foreign: [string],
      warnings: [Warning], data: Map }
FileAction  { path, action }       // action: "new" | "changed" | "deleted" | "unchanged"
counts      { new, changed, deleted, unchanged, parts, codeParts, noDescription }
SetupAction { action, path, done }
Warning     { code, message }
```

| Key | Value |
| --- | --- |
| `dryRun` | true with `--dry-run` |
| `first` | true at the first map of the repository (no `docs/ikarita/README.md` before) |
| `folder` | `"docs/ikarita"` |
| `files` | each map file and each deleted file, sorted by `path` in byte order; `path` from the root; with `--dry-run`, the action that the command would do |
| `counts` | the counts of the actions in `files`; `parts`: all parts; `codeParts` and `noDescription`: the m and the n of "n of m parts have no description" ([The core](/spec/07a-core-map.md)) |
| `setup` | each action of the setup or of the repair of [Freshness: the setup](/spec/11b-freshness-setup.md) in this run, in the order of `11b`: `action` is a code of `11b`, `path` the file that it wrote (or null), `done` false with `--dry-run` |
| `hooks` | the result of the check of the hooks of `11b` (D121): `"installed"` (each event calls `ikarita hook`), `"missing"` (at least one does not), or `"not-checked"` (with `CI` or `GITHUB_ACTIONS` = `true`, or when the repository does not use ikarita yet, as at a first map with `--dry-run`) |
| `hooksMissing` | the events that do not call `ikarita hook`, in the order `pre-commit`, `pre-merge-commit`, `post-commit`, `post-merge`; `[]` unless `hooks` is `"missing"` |
| `resolvedConflicts` | true when the command marked the unmerged paths under `docs/ikarita/` as resolved |
| `foreign` | the path of each foreign file of the folder, sorted ([The committed map](/spec/09a-committed-map.md)) |
| `data` | the complete map data of [The map data](/spec/02c-map-data.md), also with `--dry-run` |

```json
{
  "map": {
    "dryRun": true,
    "first": false,
    "folder": "docs/ikarita",
    "files": [
      {
        "path": "docs/ikarita/.gitattributes",
        "action": "unchanged"
      },
      {
        "path": "docs/ikarita/.gitignore",
        "action": "unchanged"
      },
      {
        "path": "docs/ikarita/README.md",
        "action": "changed"
      },
      …
    ],
    "counts": {
      "new": 1,
      "changed": 2,
      "deleted": 1,
      "unchanged": 30,
      "parts": 31,
      "codeParts": 29,
      "noDescription": 5
    },
    "setup": [],
    "hooks": "installed",
    "hooksMissing": [],
    "resolvedConflicts": false,
    "foreign": [],
    "warnings": [],
    "data": {
      "format": 1,
      "parts": [
        …
      ],
      …
    }
  }
}
```

## check

```text
check { current, noMap, folder, version, files: [FileGroup], counts,
        setup: [SetupAction], hooks, hooksMissing: [string],
        descriptions: Descriptions, warnings: [Warning] }
version   { map, tool }            // map: null when the README has no x-ikarita-version
FileGroup { path, group }          // group: "different" | "missing" | "extra" | "foreign"
counts    { same, different, missing, extra, foreign }
Descriptions { checked, base, mode, reason, required, missing: [Missing] }
Missing   { word, label, path, line, rule }
```

- `current` is true when the map is current. The exit code is 0 exactly
  when `current` is true and the rule of the descriptions does not fail
  (`descriptions.mode` is `"warn"`, or `descriptions.missing` is empty;
  D594).
  `noMap` is true in the case "no map yet" of `check`.
- `descriptions` is the rule of the descriptions (`10b`, D342):
  `checked` is true when a base commit was found; `base` is its full
  hash, else null; `mode` is `"fail"` or `"warn"`; `reason` is the reason
  of the note `descriptions-not-checked`, else null; `required` is
  the setting of `ikarita.toml` (D594), and `mode` is `"warn"` when it is
  false and nothing says `fail`;
  `missing` holds each
  part that the change touches and that has no description, in the
  order of the map data: its word, its label, the `path` and the `line`
  (null for a whole file) of its place, and the rule of its kind.
- `files` holds only the files in a group, sorted by `path`. With no map
  yet, `files` holds each map file that the code gives, each in the group
  `missing`.
- `counts` are the numbers of the files of each group in `files`; `same`
  is the number of map files with equal bytes (0 with no map yet).
- `version.map` is `x-ikarita-version` of the README in the folder, or
  null when there is no README (no map yet); `version.tool` is the version
  of the tool.
- `hooks` and `hooksMissing` are those of `map`.

## open

```text
open { mode, page, bytes, browser, address, server,
       repository, commit, uncommitted, start,
       compared, comparedWords, lookRecorded, setup: [SetupAction],
       warnings: [Warning] }
```

| Key | Value |
| --- | --- |
| `mode` | `"local"`, or `"file"` with `--out` |
| `page` | the absolute path of the page that the command wrote; null when the local server has the page and the file cannot be written (23c) |
| `bytes` | the size in bytes of the page that the command wrote first; when the server writes it again with all ages, the size can change (13b, D1090) |
| `browser` | true when the browser is open; false when it could not be opened; null with `--out` |
| `address` | the address of the page of the local server that continues (23c, D1021); null for a page in a file |
| `server` | that server: `{ pid, stopsAfterMinutes, stopNow }`. `stopsAfterMinutes` is 30, counted from the last page that closed; `stopNow` is the command that stops it now, for example `kill 4242`. Null for a page in a file |
| `repository`, `commit`, `uncommitted`, `start`, `compared` | the values of the snapshot, with their shapes ([Sharing](/spec/14a-sharing.md)); `commit` is `{ id }` or null (D162, D166) |
| `comparedWords` | the words of the compared point ([The compared point](/spec/13a-compared-point.md)), as line 3 of the text output |
| `lookRecorded` | true when the look was recorded; false with `--out` and when the record failed |

## hooks

```text
hooks { folder, shared, setup: [SetupAction], hooks, hooksMissing: [string],
        warnings: [Warning] }
```

- `folder` is the folder of the hooks that git uses (`git rev-parse
  --git-path hooks`): from the root when it is inside the worktree (for
  example `.git/hooks` or `.githooks`), else absolute (`10a`).
- `shared` is true when it is a folder of `core.hooksPath` outside the
  worktree, which `hooks` writes (D189).
- `setup` holds the actions of this run, in the order of `11b`, "The
  command hooks": the writes into the shared folder, then those of the
  installation; `[]` when nothing changed.
- `hooks` and `hooksMissing` are those of `map`, after the writes:
  `hooks` is never `"not-checked"`. The exit code is 0 when `hooks` is
  `"installed"`, else 1.

## hook

```text
hook { event, files: [FileAction], replaced, warnings: [Warning] }
replaced { old, new }              // full hashes; null when no commit was replaced
```

- `event` is the event of the call, or the word that was given in its
  place; with no event, null.
- `files` holds each map file that the hook wrote or deleted, with the
  `action` `new`, `changed` or `deleted`, sorted by `path`; `[]` when it
  wrote nothing or stopped.
- A failure of the hook is the item `hook-failed` (or
  `commit-not-replaced`, or `index-not-updated`) of `warnings`, never the
  error object. The exit
  code stays 0 (D73).
- `--json` can be at any place in the arguments; git never gives an
  argument `--json` to a hook, and the hook script never adds it.

## skill

The result `skill` is the one of [The skill](/spec/15-skill.md), with
one shape for each case:

```text
skill  { version, text: string | null, targets: [Target], warnings: [Warning] }
Target { path, result, before: string | null, message: string | null }
```

`text` is the skill text with `--print`, else null. `targets` is `[]`
with `--print`. `message` is null when `result` is not `refused` or
`failed`.

## describe

The result of `ikarita describe --json` ([29b](/spec/29b-description-file-command.md)):

```text
describe { written, dryRun, file, entries: [Item] | stale: [Item], warnings: [Warning] }
Item { part, label, file, by, at }
```

`written` is true when a file changed; `file` is the file of the entry of
one part, else null; `stale` takes the place of `entries` with `--stale`.

# The messages

In the tables with the columns "Reason" and "Repair", the line on
standard error is `ikarita: <reason>. <repair>`. In the other tables,
the column "Text" is the whole line. The JSON `message` is the same text
without `ikarita: `. Each text that names a command writes it in double
quotes. A hook prints its failure in one form ("The messages of the
hook"). Values in `<…>` are filled in. "Detail" means the detail lines
of the common rules. The exit code of each error is 2; a warning and a
note change no exit code. Each line of a warning or a note is one item
of `warnings` in the JSON result, with its code (`10a`). Paths are from
the root, except the absolute paths of `10a`. A path cannot start a line:
its line break is an escape (`10a`). So a line that starts with
`ikarita: ` and a fixed text of these tables is a line of the tool; the
skill (`15`) lets an agent act only on such lines, and only with their
repair (audit of M2, finding 22).

## The common errors

| Code | When | Reason | Repair |
| --- | --- | --- | --- |
| `usage` | an unknown command | `unknown command '<word>'` | `The commands are map, check, open, share, unshare and skill. Run "ikarita --help".` — the commands that the binary has, except `hook`, joined with `, ` and a last ` and ` (`10a`, "Help and version"); with only `map` and `check`: `The commands are map and check.` |
| `usage` | an unknown option | `unknown option '<option>' for "ikarita <command>"` | `Run "ikarita <command> --help".` |
| `usage` | an option two times | `the option <option> is given two times` | `Give it one time.` |
| `usage` | an option with no value | `the option <option> needs a value` | `For example: ikarita <command> <option> <example>.` — the examples: `--since HEAD~1`, `--out map.html`, `--days 7`, `--service https://ikarita.dev`, `--dir ~/.config/example-tool/skills` |
| `usage` | `unshare` with no argument | `"ikarita unshare" needs a link or an identifier` | `For example: ikarita unshare 3q2-7wAAAAC-ASNFZ4mrzQ.` |
| `usage` | `unshare` with a second argument | `"ikarita unshare" takes one link or identifier and got '<word>'` | `Put a link in single quotes. Run "ikarita unshare --help".` |
| `usage` | one argument too many | `"ikarita <command>" takes <no argument / one position> and got '<word>'` | for a command with a position (`open`, `share`): `Put a position in single quotes. Run "ikarita <command> --help".`; for a command with no argument (`map`, `check`): `Run "ikarita <command> --help".` |
| `usage` | `comment --service` with no `--link` | `--service needs --link` | `Run "ikarita comment --help".` |
| `usage` | two options that cannot go together | `<option> cannot go with <option>`; for `share --list` with a position: `--list cannot go with a position` | `Run "ikarita <command> --help".` |
| `not-a-repository` | no working folder of git | `the current folder is not inside the working folder of a git repository` | `Run the command inside the repository to map.` |
| `git-missing` | no `git` on the `PATH` | `the command "git" was not found`; when it is only in a folder of the repository (D1082), `the command "git" is only in a folder of this repository: ikarita runs no program from there` | `Install git 2.31 or later, then run the command again.`, in the second case `Install git 2.31 or later outside of this repository, …` |
| `git-too-old` | git older than 2.31 | `this is git <version>, and ikarita needs git 2.31 or later` | `Install a newer git, then run the command again.` |
| `git-failed` | a git call fails or passes 60 seconds | `"git <sub-command>" failed: <first line of its standard error, or: it did not stop in 60 seconds>` | `Run the command again; if it fails again, run that git command to see why.` In a partial clone: `This clone can lack old files (a partial clone), and ikarita does not use the network. Get them with "git fetch --refetch --no-filter" (git 2.36 or later), then run the command again.` Detail: the other lines. |
| `git-failed` | `git add` of the hook fails because git ignores a map file (D1108) | `git ignores <path> by the rule "<rule>" (<file>, line <n>)` | `To commit the map, remove this rule.` |
| `write-failed` | a file cannot be written | `<path> cannot be written (<message of the system>)`; the message of the system has no `(os error <n>)` | `Check the free space, the folder and its permissions, then run the command again.` |
| `write-failed` | the path of a file is too long for the file system (`ENAMETOOLONG`; for example more than 1 024 bytes on macOS) | `<path> cannot be written: the path is too long for the file system` | `The path of a page comes from the module path of its part: the folders after the crate in this path. Make the names of those modules shorter, or the modules less deep, then run the command again.` |
| `read-failed` | a file of the tree cannot be read (the core reads it for its hash, or a reader reads it) | `<path> cannot be read (<message of the system>)` | `Check the file and its permissions, then run the command again.` |
| `internal` | a defect of the tool, or of a reader ([The reader boundary](/spec/03a-reader-boundary.md), "The core checks the facts") | `internal error: <message>` | `Report it at https://github.com/ikarita-dev/ikarita/issues with the output of "ikarita --version".` |

**A stop always has a message** (D951). A defect in any part of the tool gives
`internal error: the tool stopped at <file>:<line>`, with the repair of the
last row, and the exit code 2. With `--json` it is the object of an error. A
hook of git shows it as a warning and never stops the commit. Before
D951, a defect outside the readers stopped the tool with no text.

## The errors of the readers

These are the errors of [The reader boundary](/spec/03a-reader-boundary.md).
`map`, `check`, `open` and `share` give them for the map of now; `hook`
gives them as `hook-failed`.

| Code | When | Reason | Repair |
| --- | --- | --- | --- |
| `command-failed` | `CommandFailed` | `"<command>" failed in <folder>: <first line of its message>` (`<folder>` is `the root of the repository` for `.`; a time-out gives the message of [The command runner](/spec/03e-command-runner.md); output that is not JSON gives `its output is not valid JSON`) | `Run the command again; if it fails again, run "<command>" in that folder to see why.` Detail: the other lines. |
| `same-stable-name` | `SameStableName` ([The stable names](/spec/02d-stable-names.md)) | `two parts have the stable name <name>: <place> and <place>` (each place `<path>:<line>`, or `<path>` when its line is null; more than two joined with `, ` and a last ` and `) | `Rename the folder or the file of one of them, then run the command again.` |
| `nothing-to-map` | `NothingToMap` ([The core](/spec/07a-core-map.md)) | `found no Cargo.toml, go.mod or Wrangler file and no TypeScript, JavaScript, Ruby, PHP or Python app in this repository, outside the folders that ikarita skips (testdata, node_modules, target, vendor, and names that start with ".")` | `ikarita v0 maps Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python code.` |

A `Cargo.toml`, a `go.mod` or a Wrangler file that cannot be read is no
error (D986, D1010, D1011): the map names it, and the commands print the
warning `manifest-unread` below. An example of an error, with its detail
lines:

```text
ikarita: "go list" failed in tools/sync: its output is not valid JSON. Run the command again; if it fails again, run "go list" in that folder to see why.
  expected value at line 1 column 1
```

## The messages of map and check

`09a`, `11a`, `11b` and `11c` copy these texts exactly.

| Code | Kind | When | Text |
| --- | --- | --- | --- |
| `tool-older` | error | the README is newer than the tool (`11c`); `<wanted>` is the map version without its build part; `<install>` is `cargo install ikarita --locked`, and when the map version has a pre-release part (D157) `cargo install ikarita --locked --version <wanted>`, because `cargo install` with no `--version` never installs a pre-release; `<made>` is `,` and, for a map version with the mark `source` (D161), `, a build from source that crates.io can lack,` | `ikarita: the map was made by ikarita <map version><made> and this is ikarita <tool version>. Install ikarita <wanted> or later: <install>` |
| `version-unreadable` | error | a header line of the README has the key `x-ikarita-version` (the text anywhere in the line, ASCII letters compared without case), and the key is not one line `x-ikarita-version: "<version>"` (`10b`, `map`, step 2); `<places>` is `line <n> is <line as written>` for each line that has the key, joined with `, ` and, before the last, ` and ` | `ikarita: the version in docs/ikarita/README.md cannot be read exactly: <places>. Write it as one line x-ikarita-version: "<version>", with double quotes and nothing else on the line, then run the command again.` |
| `map-older` | note (`check`, exit 1; `open`, D497) | the README is older than the tool (`11c`) | `ikarita: the map was made by ikarita <map version>, and this is ikarita <tool version>. Run "ikarita map" and commit to update the map.` |
| `version-raised` | note (`map`) | the map gets the newer version (`11c`) | `ikarita: the map now has the version <tool version> (it had <map version>). The CI job file installs <tool version>.` |
| `version-kept` | note (`map`) | a build from source on an older map: it keeps the version (`11c`, "The builds", D161) | `ikarita: the map keeps the version <map version>: this build of ikarita (<tool version>) is not a release, so it raises no version.` |
| `map-folder-blocked` | error | `docs` or `docs/ikarita` is a file, a symbolic link or another git repository (`09a`, step 1); `<path>` is `docs` or `docs/ikarita`, or the path in the index of a gitlink that is that folder on the disk (`Docs` on a disk that ignores the letter case, D165) | a file: `ikarita: <path> is not a folder. Move it away, then run "ikarita map" again.`; a symbolic link: `ikarita: <path> is a symbolic link. Move it away, then run "ikarita map" again.`; another git repository (`.git` in it, or a gitlink of the index at its path): `ikarita: <path> is another git repository (a submodule or a nested repository), and the map of this repository cannot be committed there. Move it away (with "git mv" for a submodule), then run "ikarita map" again.` |
| `map-folder-blocked` | error | a foreign file, a folder, or a file where a folder must be, at a path of the map (`09a`, step 2); or another git repository inside `docs/ikarita/` (`09a`, step 1), where `<path>` is the first in byte order of the folders that hold `.git` and the gitlinks of the index | `ikarita: <path> was not made by ikarita, and the map needs this path. Move it out of docs/ikarita/, then run "ikarita map" again.` (for a folder: `<path> is a folder, and the map needs this path for a page`; for a file: `<path> is a file, and the map needs a folder there`; for a symbolic link where a folder must be: `<path> is a symbolic link, and the map needs a folder there`); another git repository: `ikarita: <path> is another git repository (a submodule or a nested repository), and ikarita writes no file in it. Move it out of docs/ikarita/ (with "git mv" for a submodule), then run "ikarita map" again.` |
| `foreign-file` | warning | a foreign file in the folder (`09a`, step 5); also in the hook | `ikarita: <path> was not made by ikarita. Move it out of docs/ikarita/: ikarita owns this folder.` |
| `map-folder-ignored` | warning (`map`, `check`) | git ignores a map file that it does not track, and the `.gitignore` of the map folder cannot change that: a rule ignores the whole folder, or a person wrote that file (`09a`, D1108). `git check-ignore` runs only with the map files that are not in the list of the working folder and that git can answer for (each folder on the way is a real folder or does not exist, and none holds `.git`: no symbolic link and no other git repository, such as a submodule, on the way); `<path>` is the first in byte order. The rule, its file and its line come from `git check-ignore -v`. The warning only helps: when git refuses the call, there is no warning, and the result of the command does not change | `ikarita: git ignores <path> by the rule "<rule>" (<file>, line <n>), so the map cannot be committed and "ikarita check" does not see it. To commit the map, remove this rule.` |
| `code-ignored` | note (`map`, `open`) | git ignores a file where a framework keeps its routes or its tables ([39d](/spec/39d-nothing-silent.md), D1136); one line for all, and the first path in byte order | `ikarita: git ignores <path>, so it is not on the map.` With more: `ikarita: git ignores <path> and <n> more files with routes or tables, so they are not on the map.` |
| `read-from-files` | warning (`map`, `check`, `open`, `share`) | `go` is missing or older than a `go.mod` asks for, so the Go reader read the packages from the files ([The Go reader](/spec/05a-go-reader.md), "When go cannot answer"); one line for all: the first `go.mod`, and ` (and for <n> more)` after the reason | `ikarita: <go.mod> needs go <version>, and the go here is older. ikarita read the packages from the files and downloaded nothing. The map has each package, but go did not check the list.`; with no `go`, the reason is `the command "go" is needed for <go.mod> and was not found`; when it is only in a folder of the repository (D1082), `<go.mod> needs go, and the command "go" is only in a folder of this repository: ikarita runs no program from there`; with no version in the `go.mod`, `the go here is too old for <go.mod>` |
| `map-file-case` | warning (`map`, `check`) | a file of the tree is an alias of a map file (`10b`, step 5) | `ikarita: <alias> is the map file <path> with other letter case. Run "git mv -f <alias> <path>", then commit.` |
| `conflicts-resolved` | note | `map` put the map of unmerged paths into the index (`11d`) | `ikarita: the conflicts in docs/ikarita/ are resolved with the new map.` |
| `hooks-not-installed` | warning | a write of the setup fails, or another run of ikarita holds the lock of the installation for 5 seconds (`11b`; the path of the lock file and `another run of ikarita holds this lock`) | `ikarita: the git hooks were not installed: <path>: <system message>.` |
| `hooks-missing` | warning (`map`, `check`), at each run | a hook does not call `ikarita hook` (`11b`, D121, D188); one line for all the events; `open` and `share` print none. `<folder>` is the folder of the hooks: from the root inside the worktree, `~/<path>` inside the home folder, else absolute | `ikarita: the map does not update at each commit: the git hooks in <folder> do not run ikarita. Run "ikarita hooks" to add them.` when `ikarita hooks` can write the hook of the first such event (no `core.hooksPath`, or a folder outside the worktree that is not of husky, and no script of a hook manager); else `ikarita: the map does not update at each commit: the git hooks of this repository do not run ikarita. Run "ikarita hooks" to see the lines to add.` |
| `hook-line-needed` | warning (`hooks`) | after its writes, a hook still does not call `ikarita hook` (`11b`, D121, D188); one line for each such event | `ikarita: the git hook <event> does not run ikarita, so the map does not stay current. Add this line to <file>: (<only absolute folders>; if command -v ikarita >/dev/null 2>&1; then ikarita hook <event> "$@" </dev/null \|\| true; … fi)`, and for the file of the pre-commit framework `… Add this item to "repos:" in .pre-commit-config.yaml: - {repo: local, hooks: [{id: ikarita-<event>, … stages: [<event>]}]}` (the text ends the message, with no period; the full line and item are in `11b`; the line of `pre-commit` and `pre-merge-commit` prints `hook-no-tool` when `ikarita` is not on the `PATH`) |
| `hook-line-old` | warning (`hooks`) | a hook calls `ikarita hook` with the line of an earlier version (`11b`, D1082); one line for each such event; the exit code stays 0 | `ikarita: the git hook <event> has the line of an earlier version in <file>. When your PATH has a relative folder or a folder of this repository (npm run adds one), it can run a file of the repository as ikarita. Put this line in its place: <line>`; `item` for the file of the pre-commit framework |
| `setup` | note | each line of the setup and of the repair (`11b`) | the lines of `11b`, "The setup" |
| `no-description` | note (`map`, the hook `pre-commit`) | a part that the change since `HEAD` touches has no description (`10b`, D341, D590); one line for each part, at most 20, then one line for the others; none for a part whose description file git ignores (D593) | `ikarita: no description: <place>. <rule>` or `ikarita: no description: <n> more parts; see "Descriptions" in docs/ikarita/README.md.` |
| `settings-bad` | error (`map`, `check`) | `ikarita.toml` cannot be read, or a value breaks a rule (D594) | `ikarita: ikarita.toml:<line>: <reason>. Repair the file, then run the command again.` |
| `settings-key-old` | note (`map`, `check`) | `ikarita.toml` still has the key `template` or `custom` (D590); one note | `ikarita: ikarita.toml:<line>: the key '<key>' does nothing now: each description goes into docs/ikarita/descriptions/. Remove the key.` |
| `command-removed` | error (`template`) | the command is gone (D590) | `ikarita: "ikarita template" is gone: there is nothing to choose, each description goes into docs/ikarita/descriptions/. Write one with: ikarita describe <part> "<what it does>"` |
| `settings-key-unknown` | warning | `ikarita.toml` has a key that this version does not know; it stays | `ikarita: ikarita.toml:<line>: this version of ikarita does not know the key '<key>'. It stays as it is.` |
| `descriptions-not-checked` | note (`check`) | `check` has no base commit (`10b`, "The rule of the descriptions"; D343) | `ikarita: the descriptions of the changed parts were not checked: <reason>. The check of the map is not changed.` |
| `agents-block` | note (`map`, the hook `pre-commit`) | the tool wrote its block in `AGENTS.md` or `CLAUDE.md` (D340) | `map`: `ikarita: wrote the block of ikarita in <file>: the rules for agents.` (the last line of the output names the file to commit, `10b`); the hook, when it put the file into the commit: `ikarita: wrote the block of ikarita in <file>: the rules for agents. It is in this commit.` |
| `agents-block-unstaged` | note (the hook `pre-commit`) | the hook wrote the block, and the file had changes that are not staged (`11a`) | `ikarita: wrote the block of ikarita in <file>, but <file> has other changes that are not staged, so it is not in this commit. Commit <file>.` |
| `agents-block-broken` | note (`map`, the hook) | the marker lines of the file are not one pair | `ikarita: did not change <file>: its lines <!-- ikarita:start … --> and <!-- ikarita:end --> are not one pair. Keep one pair, or remove both.` |
| `agents-block-not-file` | note (`map`, the hook) | the file is a folder or not UTF-8 text | `ikarita: did not write the block of ikarita in <file>: it is not a regular file.` |

## The messages of the hook

`ikarita hook` prints at most one failure line, never a detail line, and
always exits 0 (D73; [Freshness: the hooks](/spec/11a-freshness-hooks.md)).

| Code | Kind | When | Text |
| --- | --- | --- | --- |
| `hook-failed` | warning | the hook cannot make or write the map: each error of this file that `map` gives in that case | `ikarita: the map was not updated: <reason>. Run "ikarita map" for the details, then commit.` `<reason>` is the reason of that error; for `tool-older`: `the map was made by ikarita <map version>, and this is ikarita <tool version>`; for `version-unreadable`: `the version in docs/ikarita/README.md cannot be read exactly: <places>`; for `map-folder-blocked`: its text up to the first `.`. A final `.` of `<reason>` (the message of git often has one) is removed, so the line has one period |
| `hook-no-tool` | warning | the hook script of `pre-commit` or `pre-merge-commit` finds no `ikarita` (`11b`; one line for each commit) | `ikarita: the map was not updated: the command "ikarita" was not found in your PATH (a folder of this repository does not count). Install it, then run "ikarita map" and commit.` |
| `commit-replaced` | note | the hook replaced a commit (D120) | `ikarita: the map was added to the commit <short old>; it is now <short new>.` |
| `commit-not-replaced` | warning | the replacement of a commit fails (D120) | `ikarita: the commit <short> has an old map: <reason>. Run "ikarita map" and commit.` `<reason>`: `it has an encoding header`, `HEAD changed during the hook`, `its author or committer cannot be copied exactly`, `it is signed with a key that is not the default key`, `it has a signature that is not OpenPGP or SSH`, `its signature cannot be read` (`11e`), or the reason of `git-failed`, with no final `.` |
| `index-not-updated` | warning | the hook replaced the commit, then a step on the real index failed (`11a`, post-commit) | `ikarita: the commit <short new> has the map, but the index still has the old map: <reason>. Run "git reset -q -- <paths>".` `<reason>` is the reason of `git-failed`, with no final `.`; `<paths>` is `docs/ikarita`, and also `.github/workflows/ikarita.yml` when the hook raised the version |

## The messages of open

| Code | Kind | When | Text |
| --- | --- | --- | --- |
| `bad-position` | error | a position that fails a step of "The position text" (`10a`) | `ikarita: the position '<text>' is not valid: <reason>.` (the text of `14c`) |
| `since-not-commit` | error | `--since` is not a commit (`13a`) | `ikarita: --since "<revision>" is not a commit of this repository.` (the text of `13a`) |
| `nothing-to-compare` | error (`comment`) | no commit before `HEAD`, or a shallow clone does not have it ([37b](/spec/37b-comment-command.md)) | `ikarita: there is no commit before HEAD to compare with. In a shallow clone, get one more commit (git fetch --deepen 1); else give --since <revision>.` |
| `comment-job-exists` | error (`comment --on`) | another file has the path | `ikarita: .github/workflows/ikarita-comment.yml exists with another text, and ikarita does not write over it. To get the text of this version, delete the file and run "ikarita comment --on" again.` |
| `comment-job-not-release` | error (`comment --on`) | a build from source | `ikarita: did not write .github/workflows/ikarita-comment.yml: this build of ikarita is not a release, and the job installs its version from crates.io. Run the command with a release.` |
| `no-comment` | note (`comment`) | the change touches no part of the app | `ikarita: no part of the app changed, so there is no comment.` |
| `no-link` | warning (`comment --link`) | no shared map was made (D1124) | `ikarita: the comment has no link to the map, it has the command that opens it: <reason>.` |
| `no-cache-folder` | error | `HOME` is not set | `ikarita: the cache folder of the user cannot be found, because HOME is not set. Set HOME, or write the page with --out <file>.` |
| `out-is-folder` | error | `--out` names a folder | `ikarita: --out names a folder: <path>. Give the path of a file, for example --out map.html.` |
| `out-in-map-folder` | error | `--out` is inside `docs/ikarita/` | `ikarita: --out cannot write in docs/ikarita/: ikarita owns this folder. Choose a file outside it.` |
| `look-not-recorded` | warning | the look cannot be recorded (`13a`) | `ikarita: could not record this look (<reason>). The next open compares as if this look did not happen.` (the text of `13a`) |
| `server-failed` | error (`open`) | the local server cannot start (23b, D393) | `ikarita: the local server of the page could not start: <reason>. Write the page as a file with: ikarita open --json` |
| `descriptions-bad` | error (each command that reads the map) | a description file of 29a cannot be read or breaks a rule | `ikarita: <file>:<line>: <reason>. Repair the file, then run the command again.` |
| `descriptions-key-unknown` | warning | an entry has a key that this version does not know; it stays | `ikarita: <file>:<line>: this version of ikarita does not know the key '<key>'. It stays as it is.` |
| `description-orphan` | warning (`map`, `check`, the hook) | an entry is no part of the map | `ikarita: <file> describes <stable name>, which is no part of the map. Run: ikarita describe --prune` |
| `manifest-unread` | warning (`map`, `check`, `open`, `share`; the hook only at the commit that changes the file, D1012) | a file that says which parts there are cannot be read, and no description is at risk (then `descriptions-kept` names it) | `ikarita: cannot read <path>:<line> (<reason>), so <what> not on the map. Repair the file, and it comes back.` The line and the reason stay out when they are not known. `<what>` comes from the name of the file: `its crate is`, `its Go module is`, `its app is`, `its gem is`, `its data stores and jobs are`, `its jobs are`, `some of its imports are` or `its parts are`; after `are`, `they come back`. At most 5 files; then one line `cannot read <n> more files. docs/ikarita/README.md names them.` A template of new projects (`{{` or `<%` in it, and no conflict of git) has no line. |
| `descriptions-kept` | warning (`map`, `check`, the hook) | a manifest cannot be read, or a code file only in part, and entries are no part of the map (29a, D985); it takes the place of `description-orphan` | `ikarita: cannot read <file>:<line> (<reason>), so ikarita keeps <n> descriptions. Their parts are not on the map now. Repair the file, and they show again.` (for one: `1 description. Its part is … Repair the file, and it shows again.`; `<file> (and <n> more)`). For a code file that the map reads only in part: `cannot read all of <file>, …` with a last sentence, `If a part is really gone, run: ikarita describe --prune` |
| `describe-prune-unread` | error (`describe --prune`) | the same | `ikarita: removed nothing: ikarita cannot read <file>, so these parts can come back. Repair the file first. To remove one text now, run "ikarita describe <name> --remove" with its name:`, then each name on its line |
| `description-moved` | warning (`map`, the hook) | an entry followed its part | `ikarita: the description of <stable name> is now the description of <stable name>.` |
| `description-removed` | warning (`map`, the hook) | an entry went with its part | `ikarita: removed the description of <stable name>: the part is gone.` |
| `descriptions-renewed` | warning (`map`, the hook) | entries got a new hash of the same code at an update of the tool (D760) | `ikarita: <n> descriptions have a new code hash: this version of ikarita finds more in their parts, and their code did not change.` (`1 description has … its part, and its code`) |
| `describe-unknown-part` | error (`describe`) | the text names no part | `ikarita: '<text>' is no part of the map. Give the path of its file from the root of the repository, or its stable name from its page in docs/ikarita/.` |
| `describe-ambiguous` | error (`describe`) | a path of two parts or more | `ikarita: '<text>' is the path of <n> parts. Give one of these stable names:`, then each name on its line |
| `describe-bad-text` | error (`describe`) | the text breaks a rule of 29a | `ikarita: the text cannot be a description. <rule>` |
| `describe-by-missing` | error (`describe`) | no `--by` with no terminal | `ikarita: the description needs the name of its writer. Add --by <tool>/<model>, for example --by claude-code/claude-opus-5-5.` |
| `describe-bad-by` | error (`describe`) | the value of `--by` breaks a rule | `ikarita: --by <rule>. Use <tool>/<model> or human:<name>.` |
| `describe-import-skipped` | warning (`describe --import`) | a doc comment cannot be an entry | `ikarita: did not import the doc comment of <stable name>: <rule>` |
| `compared-map-failed` | warning | the map of the compared point cannot be made (`13a`) | `ikarita: no change to show: the map of <short> could not be made. <message of the error, without "ikarita: ">` |

## The messages of skill

The texts of [The skill](/spec/15-skill.md), copied exactly:

| Code | Kind | When | Text |
| --- | --- | --- | --- |
| `no-home` | error | `HOME` is not set and no `--dir`; with `--json`, the result is the error object with this code | `ikarita: HOME is not set. Give the folder with --dir <folder>.` |
| `skill-foreign` | error (one target) | a different `SKILL.md` | `ikarita: did not write <path>: a different SKILL.md is there. Move it, or install with --dir <folder>.` |
| `skill-not-file` | error (one target) | a link or not a regular file | `ikarita: did not write <path>: it is not a regular file.` |
| `skill-write-failed` | error (one target) of `skill`; warning of `map` (D327) | the write fails | `ikarita: could not write <path> (<system message>).` |
| `skill-outdated` | note (`map`, `open`) | an installed skill of a different version | `ikarita: the skill at <path> is for ikarita <its version>, and this is ikarita <tool version>. Run "ikarita skill" to update it.` |
| `skill-installed` | note (`map`) | the first map installed the skill (D327, D334) | `ikarita: installed the skill for Claude Code (<folder>) and for other agents (<folder>). Set IKARITA_NO_SKILL=1 to stop this.` |
| `skill-updated` | note (`map`) | a map updated an older skill of ikarita (D327, D334) | `ikarita: updated the skill for other agents (<folder>) from ikarita <its version> to <tool version>.` |

## The messages of share and unshare

[Sharing: the commands](/spec/14c-share-commands.md) owns when each one
happens; this table owns the codes and the texts, and `14c` copies them.

| Code | Kind | Text |
| --- | --- | --- |
| `too-large` | error | `ikarita: the locked map is <n> bytes; the share service accepts at most 2097152 bytes (2 MiB). Share the page as a file: "ikarita open --out <file>".` (before the lock: `the map is <n> bytes before the lock; the limit is 33554432 bytes (32 MiB)`) |
| `share-network` | error | `ikarita: cannot reach the share service at <address>: <reason>. Nothing was shared. Check the network, then run the command again.` |
| `share-timeout` | error | `ikarita: the share service at <address> did not answer in 60 seconds. If it stored the map, nobody can open it, because the key is not kept; it stops by itself. Run the command again.` |
| `version-unknown` | error | `ikarita: the share service at <address> has no view for ikarita <version>. Install a released version of ikarita, or send to your own service with --service.` |
| `too-many-requests` | error | `ikarita: the share service received too many shares from this address. Wait <s> seconds, then run the command again.` |
| `share-refused` | error | `ikarita: the share service refused the map: <message of the service> (<code of the service>).` |
| `share-answer` | error | `ikarita: the answer of <address> (HTTP <status>) is not an answer of an ikarita share service. Check the address.` |
| `bad-days` | error | `ikarita: --days must be a whole number from 1 to 90, not '<value>'.` |
| `bad-service` | error | `ikarita: the address of the share service is not valid: <address>. Use https://<host>, or http://localhost:<port> for a local test.` ([Sharing](/spec/14a-sharing.md)); also of `open` without `--out` (D192) |
| `shares-damaged` | error | `ikarita: the record of shares <path> is damaged. Move it away, then run the command again.` |
| `bad-share-argument` | error | `ikarita: '<argument>' is not a shared link or an identifier.` |
| `share-unknown` | error | `ikarita: this computer did not make the share <id>, so it has no delete key for it. Only the computer that made a share can delete it. It stops by itself on its date.` |
| `delete-refused` | error | `ikarita: the share service refused the delete key of <id>.` |
| `record-not-written` | warning | `ikarita: the share was made, but this computer could not record its delete key (<reason>). It cannot be deleted before it stops on <date>.` |

`share` also gives the common errors, the errors of the readers,
`bad-position`, `since-not-commit` and the warnings of `open`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D57 | The JSON results |
| D59 | The errors of the readers |
| D1012 | The messages of map and check (`manifest-unread`) |
| D68 | check |
| D70 | map (`setup`) |
| D57, D73 | hook |
| D73, D120 | The messages of the hook |
| D121 | map (`hooks`); The messages of map and check (`hooks-missing`) |
| D188, D189 | hooks; The messages of map and check (`hooks-missing`, `hook-line-needed`) |
| D192 | The messages of share and unshare (`bad-service` of `open`) |
| D71 | The messages of map and check |
| D82 | open (`mode`) |
| D84, D85 | The messages of share and unshare |
| D340, D341, D342, D343 | check (`descriptions`); The messages of map and check (`no-description`, `descriptions-not-checked`, `agents-block`) |

# Related

- [The commands: the common rules](/spec/10a-commands.md)
- [The commands: map and check](/spec/10b-commands-map-check.md)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
- [The map data](/spec/02c-map-data.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Rust reader](/spec/04a-rust-reader.md)
- [The Go reader](/spec/05a-go-reader.md)
- [The Wrangler reader](/spec/06a-wrangler-reader.md)
- [The committed map](/spec/09a-committed-map.md)
- [The commands: tests](/spec/10e-commands-tests.md)
- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
- [The compared point](/spec/13a-compared-point.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
