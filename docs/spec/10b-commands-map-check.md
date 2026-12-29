---
type: Spec
title: "ikarita v0 spec — the commands: map and check"
description: "Specifies the steps, the options, the text output and the help text of ikarita map and ikarita check."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T22:50:42+09:00" }
---

This file is the second of five files on the commands. It gives the steps,
the options, the lines of the text output and the exact help text of
`ikarita map` and `ikarita check`. The rules that apply to each command
(the repository, git, the streams, the exit codes, the form of JSON, the
position text) are in [The commands: the common rules](/spec/10a-commands.md).
`open`, `skill`, `share`, `unshare` and `hook` are in
[The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md).
The JSON result of each command and the text of each message are in
[The commands: JSON and messages](/spec/10d-commands-output.md).

In the text output, a **file line** is a word in a field of 9 characters
(the word, then spaces up to 9 characters), one space, and a path from the
root. The lines below use `example-shop`.

# ikarita map

Writes the committed map of the working folder in `docs/ikarita/` (D57).

1. Check the arguments, the repository and git
   ([the common rules](/spec/10a-commands.md)).
2. The versions of
   [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md):
   when `x-ikarita-version` of `docs/ikarita/README.md` is newer than the
   tool, stop with `tool-older`, exit 2. Nothing is written. When it is
   older, the map gets the version of the tool, and the CI job file too
   (the note `version-raised`). A build from source never raises a
   version and gives a new map the mark `+source`; a release build adopts
   a map with the mark (`11c`, "The builds", D161). The tool reads the version exactly only
   from one header line `x-ikarita-version: "<version>"`. A header line
   **has the key** when it contains the text `x-ikarita-version`
   anywhere, with ASCII letters compared without case. When a header line
   has the key in any other form (single quotes, no quotes, a comment
   after the value, a space before `:`, a quoted or indented key, a block
   scalar, a flow mapping such as `meta: { x-ikarita-version: "9.0.0" }`,
   a complex key `? x-ikarita-version`, other letter case such as
   `X-IKARITA-VERSION`, a longer key such as `x-ikarita-versions`, or the
   key two times), stop with `version-unreadable`, exit 2, with each line
   that has the key, as written, and its number. The tool does not read
   YAML: a key written with YAML escapes (`"x-ikarita-versi\u006fn"`) is
   out of scope and is not found. Nothing is
   written: `map` never writes its own version over a version that it
   cannot read, and an install does not repair it; the person writes the
   one exact line. A version that the line gives exactly and that does
   not parse (a pre-release, a number that is too large) is newer than
   the tool: `tool-older`.
3. The repair of the setup (D70) and the check of the hooks (D121) of
   [Freshness: the setup](/spec/11b-freshness-setup.md); with `--dry-run`,
   only the check; with `CI` or `GITHUB_ACTIONS` = `true`, neither.
4. Make the map of the working folder
   ([The core](/spec/07a-core-map.md)). The tree is the working folder,
   with the changes that are not committed
   ([The compared point](/spec/13a-compared-point.md), "Now"). A reader error stops the
   command; nothing is written (D59).
5. Make the map files and compare each with the folder
   ([The committed map](/spec/09a-committed-map.md)): each map file is
   `new` (no file at its path), `changed` (other bytes) or `unchanged`;
   each file of ikarita that is not a map file is `deleted` (also a hard
   link to a map file), except an **alias**: a path that differs from a
   map file only in the letter case of its name, when both are one entry
   on the disk (the same device and inode; when neither is on the disk,
   when the disk ignores the case, as for a gitlink in step 1 of `09a`)
   and the listing of their folder lacks the exact name of one of them
   (on a disk that ignores the case, `Readme.md` is `README.md`). On a
   disk that keeps the case, `Readme.md` is a stale file, also when
   `README.md` is not on the disk yet, and so is a hard link under
   another case. An alias is never
   deleted; `map` and `check` give the warning `map-file-case` for it,
   with the `git mv -f` that repairs the index. The checks 1
   and 2 of the safety rule of `09a` stop the command with
   `map-folder-blocked`, exit 2, before any write and any delete, also
   with `--dry-run` and `--json`: also another git repository (a
   submodule or a nested repository) at `docs`, at `docs/ikarita` or
   inside it, also a submodule in another letter case on a disk that
   ignores it (`09a`, step 1, D165).
6. With `--dry-run`, stop here and print. The command writes nothing: no
   page, no hook, no setting, no index.
7. Write the folder: the steps 3 to 6 of the safety rule of `09a`, with
   the rule of "No partial map" of the common rules.
8. When `docs/ikarita/README.md` did not exist before step 7, this is the
   **first map** of the repository: do the setup of `11b` (the hooks, the
   merge setting, the check of the hooks, the CI job file) (D70, D121).
   The setup never changes another file of the repository. Its lines go
   to standard error, in the order of `11b`. With `CI` or
   `GITHUB_ACTIONS` = `true`, the first map writes the map and the CI job
   file, installs no hook, sets no merge setting, and prints the one line
   `hooks-skipped-ci` of `11b` that says so. A build from source writes
   no CI job file. When a release build adopts a map with the mark, it
   writes the CI job file as the setup does, when no file has its path
   (`11c`, "The builds").
9. When `git ls-files -u -z -- docs/ikarita` prints at least one path,
   put the map into the index with "The paths that ikarita adds" of
   [Freshness: the hooks](/spec/11a-freshness-hooks.md) (only files of
   ikarita, never a foreign file), and print the note
   `conflicts-resolved` ([Freshness: merges](/spec/11d-freshness-merges.md),
   D122). In each other case, `map` does not change the index (D68): the
   person or the agent commits.
10. The skill (D327, [The skill](/spec/15-skill.md), "The skill at
    `map`"): at the first map, install it in `~/.claude/skills/` and
    `~/.agents/skills/` when these folders are there; at each map, update
    an older skill of ikarita. Not with `--dry-run`, `--no-skill`, in CI or
    with `IKARITA_NO_SKILL` set. Then the note of the skill when an
    installed skill is still for a different version of the tool.
11. The block of `AGENTS.md` (D340, "The block of AGENTS.md" below): not
    with `--dry-run`, `--no-agents`, in CI or with `IKARITA_NO_AGENTS`
    set.
12. The changed parts with no description (D341, "The descriptions of
    the changed parts" below): one note for each part that the change
    since `HEAD` touches and that has no description. Also with
    `--dry-run`.

`map` reads no git history (D69), except the commit `HEAD` for the notes
of step 12. It is idempotent: a second run with no
change of the code writes nothing and prints that the map is current.

## The text output

```text
new       docs/ikarita/crate/shop-api/routes/refunds.md
changed   docs/ikarita/README.md
changed   docs/ikarita/crate/shop-api.md
deleted   docs/ikarita/crate/shop-api/routes/legacy.md
Wrote the map in docs/ikarita/: 1 new, 2 changed, 1 deleted, 31 unchanged.
5 of 30 parts have no description.
To commit only the map, you can run:
  git add docs/ikarita
  git commit -m "Update the ikarita map" -- docs/ikarita
```

1. One file line for each file that is `new`, `changed` or `deleted`,
   sorted by path in byte order. No line for an unchanged file.
2. The summary. When nothing changed:
   `The map in docs/ikarita/ is current: 35 files, nothing to write.`
3. Only when n is not 0, where n and m are the counts of
   [The core](/spec/07a-core-map.md):
   `<n> of <m> parts have no description. Write one with: ikarita describe
   <part> "<what it does>"`. For one part: `1 of <m> parts has`.
4. How to commit the files of ikarita that wait for a commit (D970, I15).
   It is a suggestion to copy. See "The lines for the commit" below. No
   line when they are all in a commit, also when this run wrote nothing.

With `--dry-run`, lines 1 and 3 are the same, line 2 is
`Nothing was written (--dry-run): 1 new, 2 changed, 1 deleted, 30 unchanged.`,
line 4 is not printed, and at a first map one more line comes last:
`This repository has no map yet. Without --dry-run, the command also installs the git hooks and writes the CI job file.`
(a build from source: `This repository has no map yet. Without --dry-run, the command also installs the git hooks.`).
No line of the setup is printed.

The texts of the setup come with step 14 of
[The build order](/spec/16c-build-order.md), with the command `hook`.
Before it, the last line of a first map with `--dry-run` is only
`This repository has no map yet.`, and the help of `map` has no
paragraph `The first map of a repository …`. The test of the help leaves
this paragraph out when `ikarita help hook` is a usage error.

Standard error has the warning `foreign-file` of each foreign file of
`09a`, the warnings `map-file-case` (step 5) and `map-folder-ignored`
(git ignores the map folder, and by which rule) of
[The commands: JSON and messages](/spec/10d-commands-output.md), which
`check` gives too, the lines of the setup and of the repair of `11b`, the one line
`hooks-missing` of the check of the hooks (D121, D188), the notes of steps
9 to 12, and as the last one the note `code-ignored` ([39d](/spec/39d-nothing-silent.md), D1136).
`check` and the hooks do not have this note.

### The lines for the commit

They name the files that wait in git, not only the files that this run
wrote, in this order: `docs/ikarita`, or `docs/ikarita/descriptions` when
only description files wait; `.github/workflows/ikarita.yml`; `AGENTS.md`;
`CLAUDE.md`. The last three only when their one change since `HEAD` is
the one that ikarita writes. With an edit of the person in it, the file
is a file of the person and is not named.

1. Only files of ikarita wait:

   ```text
   To commit the map, you can run:
     git add docs/ikarita .github/workflows/ikarita.yml AGENTS.md
     git commit -m "Add the ikarita map"
   ```

   The message is `Add the ikarita map` when `HEAD` has no map, else
   `Update the ikarita map`. When no file of the map waits, the lines say
   `To commit the files of ikarita, you can run:` and the message is
   `Update the files of ikarita`. The `git add` line names only the files
   that are not staged; with none, there is no such line.
2. Other files wait too, and the map alone is right: the first line is
   `To commit only the map, you can run:`, and ` -- <the files>` comes
   after the message. Then git leaves each other file as it is, also a
   staged one.
3. The code changed too, and the map alone is not right. The map shows
   the working folder, so without the hooks a commit of only the map would
   show code that is not in the commit, and `ikarita check` would fail in
   CI. With the hooks, the commit would be empty: the hook writes the map
   of the commit again, and that map did not change.

   ```text
   Your code changed too: commit it with the map.
     git add docs/ikarita
   ```

   With the hooks, the first line also has ` The git hook adds the map.`,
   and the `git add` line names only what the hook does not add: the
   description files, the CI job file and the files of the block. With
   none, there is no such line. ikarita gives no message here, because it
   does not know the reason of the change.
4. A merge, a rebase, a cherry-pick or a revert waits: as 3, with the
   first words `A merge is not finished: commit the map with it.` Git
   refuses a commit of only some paths in a merge.
5. A file that ikarita did not make waits in `docs/ikarita/`: one line,
   `Before you commit the map, move the files that ikarita did not make out of docs/ikarita/.`

The map alone is right when no other file waits, when the hooks are
installed and `HEAD` has no map yet, when no file of the map waits, or
when the map of `HEAD` with the waiting files of ikarita has the same
bytes as the map on the disk. ikarita makes this second map only when no
changed file is the file of a part (then the answer is no).

Each path starts at the folder of the person (`../` for each step to the
root), so it needs no quotes in a shell. When a git call fails, there is
no line. `--json` has no field for this, and the hooks print nothing.

## The block of AGENTS.md

The rules for any agent are in a block of `AGENTS.md` at the root of the
repository, which ikarita writes and keeps current (D340). The block
starts with the line `<!-- ikarita:start <version> -->` and ends with the
line `<!-- ikarita:end -->`. The version is the version of the tool, as
the mark of the skill (D344). The text for ikarita 0.1.0:

```markdown
<!-- ikarita:start 0.1.0 -->
## The map of this repository (ikarita)

`docs/ikarita/` is the map of the architecture of this repository. The tool
ikarita writes it from the code at each commit.

Before you change code:

1. Read `docs/ikarita/README.md`. Then read the page of each part that you
   will change, and its "Used by": these parts can break.
2. When a part that you change has no description, or its description no
   longer says what it does, run
   `ikarita describe <path> "<what it does>" --by <your tool/model>`
   in the same change. The first sentence says what the part does for the
   app. Never add description comments to code files.
3. Never edit `docs/ikarita/` by hand.
4. In the body of each commit, say what was wrong or missing for the user,
   in plain words, not what the code does. Never invent this reason. Keep
   the style of the repository for the subject.

Each commit prints the changed parts with no description. ikarita writes
this block and keeps it current: do not edit it.
<!-- ikarita:end -->
```

There is one text for each repository (D590, D591). Rule 4 gives the view Change
its reasons (D936, [36a](/spec/36a-where-and-why.md)).

1. **`AGENTS.md`.** With no file, `map` makes it with only the block.
   With a file and no marker line, the block goes at the end, after one
   empty line. With one start line before one end line, the lines from
   the start line to the end line become the block, unless they are the
   block already or the block has a newer version (a tool never writes
   over the block of a newer tool). Each line outside the markers stays,
   byte for byte. The block takes `\r\n` when the file has one.
2. **`CLAUDE.md`.** Only when it exists: the same rule, except when the
   file imports `AGENTS.md` (a word `@AGENTS.md` or `@./AGENTS.md`) and
   has no marker line. The tool never makes `CLAUDE.md`.
3. Other marker lines (a start line with no end line, two pairs, an end
   line first) change nothing; the note `agents-block-broken` says so. A
   symbolic link is left with no note (a link from `CLAUDE.md` to
   `AGENTS.md` is usual). A folder or a file that is not UTF-8 text is
   left with the note `agents-block-not-file`.
4. Each file that the step writes gives the note `agents-block`:
   `ikarita: wrote the block of ikarita in AGENTS.md: the rules for agents.`
   The last line of the text output names the file to commit (line 4 of
   "The text output").
5. Nothing is written in CI (`CI` or `GITHUB_ACTIONS` = `true`), with
   `--dry-run`, with `--no-agents`, or with the variable
   `IKARITA_NO_AGENTS` set and not empty: the same rule as the skill
   (D327). A person who does not want the block sets the variable in the
   profile of the shell. `check`, `open`, `share` and `unshare` never
   write it, and `check` never fails because the block is missing or old.
6. The hook `pre-commit` writes the block too, with its own rule of the
   index ([Freshness: the hooks](/spec/11a-freshness-hooks.md)).

A file in which a person removed the block gets it again at the next
`map`: the option and the variable are the ways to keep it out.

## The descriptions of the changed parts

`map` and the hook `pre-commit` name each part that the change touches
and that has no description (D341). The change of `map` goes
from `HEAD` to the working folder (the untracked files that git does
not ignore are new). The change of the hook goes from `HEAD` to the
index of the commit. With no commit yet, each file is new. "A part that
the change touches" is the rule of `check` below. The notes, on
standard error:

One line `no-description` for each part, with the command to run (D519):

```text
ikarita: no description: crates/shop-api/src/refunds.rs. Run: ikarita describe crates/shop-api/src/refunds.rs "<what it does>" --by <you>
```

A part whose description file git ignores has no line (D593).

1. One line for each part, in the order of the map data, at most 20.
   With more parts, one more line:
   `ikarita: no description: <n> more parts; see "Descriptions" in docs/ikarita/README.md.`
   (`1 more part` for one).
   No total line comes after them (D393).
2. A line has the place of the part (`<path>`, or `<path>:<line>` for a
   module written inside a file) and the command of "The rule of a part"
   below.
4. The notes never stop `map` or a commit. When git fails, there is no
   note.

## The help

```text
Write the map of the code to docs/ikarita/.

Usage: ikarita map [--dry-run] [--no-skill] [--no-agents] [--json]

Reads the working folder of this git repository, also the changes that
are not committed. Writes one markdown page for each part and deletes the
pages of parts that no longer exist. Commit docs/ikarita/ with the code.
Never edit docs/ikarita/ by hand.

Each map keeps the block of ikarita in AGENTS.md current (the rules for
agents), and names each changed part with no description. An entry of a
description file follows its part when git renames the file.

The first map of a repository also installs the git hooks of ikarita,
writes .github/workflows/ikarita.yml and, when ~/.claude or ~/.agents is
there, the skill for agents. Each map updates an older skill of ikarita.

Options:
  --dry-run    Write nothing; print what would change
  --no-skill   Do not install or update the skill (or IKARITA_NO_SKILL=1)
  --no-agents  Do not write the block in AGENTS.md (or IKARITA_NO_AGENTS=1)
  --json       Print the result and the map data as one JSON document
  -h, --help   Show this help

Exit codes: 0 the map is written or already current, 2 an error.

Examples:
  ikarita map                      write the map
  ikarita map --dry-run            see which pages would change
  ikarita map --json --dry-run     the map data for an agent; writes nothing
```

An agent that needs the map data runs `ikarita map --json --dry-run`: the
data is in the result, and the command writes nothing (D57).

# ikarita check

Compares the committed map with the map that the code gives (D57, D68).

1. Check the arguments, the repository and git. Do the repair of the
   setup and the check of the hooks (D70, D121), except with `CI` or
   `GITHUB_ACTIONS` = `true`.
2. The version rule of `11c`: when the README is newer than the tool,
   stop with `tool-older`, exit 2. A key that the tool cannot read
   exactly stops it with `version-unreadable`, exit 2 (`map`, step 2).
3. Make the map of the working folder in memory. A reader error stops the
   command with exit 2: the check could not run.
4. Make the map files and compare them with the files of `docs/ikarita/`
   in the working folder (the tracked files, and the files that git does
   not track and does not ignore), byte for byte. Each file is in one
   group of `09a`: `different`, `missing`, `extra` or `foreign`, or it is
   the same.
5. The rule of the descriptions (D342), only with a base (below).
6. Exit 0 when each map file is the same, no file is in a group, and the
   rule of the descriptions does not fail. Else exit 1.

`check` has no check 1 or 2 of the safety rule and never stops with
`map-folder-blocked`. When `docs` or `docs/ikarita` is a symbolic link
or another git repository, no file there is a file of ikarita (`09a`):
`check` prints that the repository has no map yet, or puts each such
file in `foreign`, and exits 1. A file under a symbolic link or in
another git repository inside `docs/ikarita/` is in `foreign` too.

`check` writes nothing in the working folder and never changes the index.
The check of the map reads no git history, so a CI job with only the
last commit can run it (D69). Only the rule of the descriptions reads the
base commit and the change since it. In CI, the job of `11c` runs `ikarita check` at each push and each
pull request; exit 1 and exit 2 both make the job red. CI does not repair
the map (D68).

## The rule of the descriptions

**The base.** The option `--base <commit>`, else the variable
`IKARITA_BASE` when it is set (also empty). The tool resolves it with
`git rev-parse -q --verify --end-of-options <base>^{commit}`. The CI job
file of `11c` gives `HEAD^1` for a pull request (the first parent of the
merge commit that GitHub checks out: the change of the pull request
only) and `github.event.before` for a push (D343).

**With no base, the rule does not run and does not fail** (D343). The
check of the map is the same. The note `descriptions-not-checked` says
why, on standard error:

| Case | The reason in the note |
| --- | --- |
| No option and no variable, outside CI | No note |
| No option and no variable in CI, or an empty base | `no base commit was given (--base or IKARITA_BASE). The CI job file of ikarita gives it` |
| A base of only `0` (the push of a new branch) | `the push made a new branch, so no commit comes before it. A pull request checks them` |
| A commit that this clone does not have (a first commit with `HEAD^1`, a shallow clone, a forced push) | `the commit '<base>' is not in this clone (a first commit, or a clone with too little history: use fetch-depth: 0)` |

The line: `ikarita: the descriptions of the changed parts were not checked: <reason>. The check of the map is not changed.`

**The change** goes from the base commit to the working folder:
`git diff --name-only -z --no-renames --no-relative --no-ext-diff
--no-textconv --ignore-submodules <base> --`, and each file that git does
not track and does not ignore. A renamed file is a new file.

**A part that the change touches** (D342). Only a part that can have a
description in the code counts: a code part (an App, or a part inside an
App) that is not a folder, and only when it has no description now
("No description yet."). A folder, an outside service, a
database, a job, a web address and a file of a language that no reader
reads never count. A part with a description never counts. Then:

| Kind | The change touches it when |
| --- | --- |
| Rust crate | the root file of its main target (its `code`) or its `Cargo.toml` changed or is new: the two places of its description |
| Rust module in its own file | its file changed or is new |
| Rust module written inside a file (`mod x { … }`) | its file is new, or a hunk of `git diff -U0 <base> -- <file>` changes a line of its span or removes lines inside it (the rule of `13b`): a change of another line of the file does not touch it |
| Go module | its `go.mod` changed or is new |
| Go package | one of its Go files (`.go` in its files) changed or is new |
| JavaScript or TypeScript App | the file of its `code` (its `package.json`, else its Wrangler file, its `index.html` or its entry file) changed or is new |
| JavaScript or TypeScript file | its file changed or is new |
| A code kind of a later reader | the file of its `code` changed or is new |

A part that is new because of a change of another file (a `mod x;` line
added for an `x.rs` that was already there) is not touched; its parent
file is. So the parts that did not change never count, and a repository
with many parts with no description can adopt the rule at once.

**The mode.** The option `--descriptions <fail|warn>`, else the variable
`IKARITA_DESCRIPTIONS` when it is set and not empty, else `fail` when
`ikarita.toml` has `required = true` under `[descriptions]`, else `warn`
(D594). Another
value is a usage error, exit 2:
`ikarita: --descriptions must be fail or warn, not 'soft'. Run "ikarita check --help".`
(with the name of the variable when the value comes from it). In the mode
`fail`, a touched part with no description makes the exit code 1. In the
mode `warn`, which is the default, the exit code does not change. The CI
job file gives `IKARITA_DESCRIPTIONS` from a variable of the GitHub
repository, so a team can change the mode with no change of a file.

**The rule of a part**, at the end of each line, is the command to run:
`Run: ikarita describe <path> "<what it does>" --by <you>`. The path is
one word of a shell (in single quotes when it needs them). It is the
stable name when the path is not only the path of this part (29b). A part
whose description file git ignores has no line (D593).

## The text output

The map is current:

```text
The map in docs/ikarita/ is current: 35 files.
```

The map is current, and a part that the change touches has no
description. In the mode `warn`, which is the default (exit 0):

```text
The map in docs/ikarita/ is current: 35 files.
warning: no description: crates/shop-api/src/refunds.rs. Run: ikarita describe crates/shop-api/src/refunds.rs "<what it does>" --by <you>
This is only a warning: the check does not fail on it.
```

In the mode `fail` (exit 1):

```text
The map in docs/ikarita/ is current: 35 files.
error: no description: crates/shop-api/src/refunds.rs. Run: ikarita describe crates/shop-api/src/refunds.rs "<what it does>" --by <you>
To make this a warning, set the variable IKARITA_DESCRIPTIONS to warn (on GitHub: a variable of the repository), or run "ikarita check --descriptions warn".
```

The lines of the rule come after the lines of the map, also when the map
is not current. Each part is on its own line, with no header line (D393).

The map is not current:

```text
different docs/ikarita/README.md
different docs/ikarita/crate/shop-api.md
missing   docs/ikarita/crate/shop-api/routes/refunds.md
The map in docs/ikarita/ is not the map of the code: 2 different, 1 missing, 0 extra, 0 foreign.
Run "ikarita map" and commit the result.
```

1. One file line for each file in a group, sorted by path in byte order.
2. The summary line, with the four counts.
3. When the count of `foreign` is not 0:
   `Move each foreign file out of docs/ikarita/: ikarita owns this folder.`
4. Always last: `Run "ikarita map" and commit the result.`

When the tree has no `docs/ikarita/README.md` and no file of ikarita in
the folder, the output is only two lines, and the exit code is 1:
`This repository has no map yet (no docs/ikarita/README.md).` and
`Run "ikarita map" and commit the result.`
With `--json`, each map file that the code gives is in `files`, in the
group `missing`; the counts agree with `files`; `version.map` is null
([The commands: JSON and messages](/spec/10d-commands-output.md)). The
key `descriptions` of the JSON result holds the rule: `checked`, `base`
(the full hash), `mode`, `reason` and `missing` (each part: `word`,
`label`, `path`, `line`, `rule`).

When the README is older than the tool, `check` prints the note
`map-older` of `11c` to standard error (not for a build from source,
which keeps the older version: `11c`, "The builds"), exits 1, and the README is in the
group `different`. The other files are compared as usual.

## The help

```text
Fail when docs/ikarita/ is not the map of the code, and name each changed
part with no description.

Usage: ikarita check [--base <commit>] [--descriptions <fail|warn>] [--json]

Makes the map of the working folder in memory and compares it with the
files in docs/ikarita/, byte for byte. With a base commit, it also names
each part that changed since that commit and has no description. That is
a warning. It fails when ikarita.toml has "required = true" under
[descriptions]. Writes nothing. Run it in CI at each push and each pull
request: the CI job file of ikarita gives the base.

Options:
  --base <commit>        The commit before the change (or IKARITA_BASE)
  --descriptions <mode>  fail or warn on a changed part with no description,
                         whatever ikarita.toml says (or the variable
                         IKARITA_DESCRIPTIONS)
  --json                 Print the result as one JSON document
  -h, --help             Show this help

Exit codes: 0 the map is current, 1 the map is not current or a changed
part needs a description, 2 the check could not run.

Examples:
  ikarita check
  ikarita check --base origin/main
  ikarita check --json
```

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D57 | ikarita map; ikarita check |
| D58 | ikarita map (the count of descriptions) |
| D59 | ikarita map (steps 4, 7) |
| D66, D68 | ikarita map (step 9); ikarita check |
| D69 | ikarita map; ikarita check |
| D70 | ikarita map (steps 3, 8); ikarita check (step 1) |
| D121 | ikarita map (steps 3, 8); ikarita check (step 1) |
| D122 | ikarita map (step 9) |
| D340 | ikarita map (step 11); The block of AGENTS.md |
| D341 | ikarita map (step 12); The descriptions of the changed parts |
| D342, D343 | ikarita check (steps 5, 6); The rule of the descriptions |

# Related

- [The commands: the common rules](/spec/10a-commands.md)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [The core](/spec/07a-core-map.md)
- [The committed map](/spec/09a-committed-map.md)
- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
- [Freshness: merges](/spec/11d-freshness-merges.md)
- [The compared point](/spec/13a-compared-point.md)
- [The skill](/spec/15-skill.md)
