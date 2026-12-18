---
type: Spec
title: "ikarita v0 spec — the commands: map and check"
description: "Specifies the steps, the options, the text output and the help text of ikarita map and ikarita check."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-18T10:55:00+09:00" }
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

`map` reads no git history (D69). It is idempotent: a second run with no
change of the code writes nothing and prints that the map is current.

## The text output

```text
new       docs/ikarita/crate/shop-api/routes/refunds.md
changed   docs/ikarita/README.md
changed   docs/ikarita/crate/shop-api.md
deleted   docs/ikarita/crate/shop-api/routes/legacy.md
Wrote the map in docs/ikarita/: 1 new, 2 changed, 1 deleted, 30 unchanged.
5 of 29 parts have no description in the code.
Commit docs/ikarita/ with the code.
```

1. One file line for each file that is `new`, `changed` or `deleted`,
   sorted by path in byte order. No line for an unchanged file.
2. The summary. When nothing changed:
   `The map in docs/ikarita/ is current: 33 files, nothing to write.`
3. `<n> of <m> parts have no description in the code.`, where n and m are
   the counts of [The core](/spec/07a-core-map.md), only when n is not 0.
   The skill tells an agent to write these doc comments (D58).
4. When the command wrote a file: `Commit docs/ikarita/ with the code.`
   At the first map, or at the adoption of `11c`, when the CI job file
   was written, the line is
   `Commit docs/ikarita/ and .github/workflows/ikarita.yml with the code.`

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
(git ignores a map file) of
[The commands: JSON and messages](/spec/10d-commands-output.md), which
`check` gives too, the lines of the setup and of the repair of `11b`, the one line
`hooks-missing` of the check of the hooks (D121, D188), and the notes of steps
9 and 10.

## The help

```text
Write the map of the code to docs/ikarita/.

Usage: ikarita map [--dry-run] [--no-skill] [--json]

Reads the working folder of this git repository, also the changes that
are not committed. Writes one markdown page for each part and deletes the
pages of parts that no longer exist. Commit docs/ikarita/ with the code.
Never edit docs/ikarita/ by hand.

The first map of a repository also installs the git hooks of ikarita,
writes .github/workflows/ikarita.yml and, when ~/.claude or ~/.agents is
there, the skill for agents. Each map updates an older skill of ikarita.

Options:
  --dry-run   Write nothing; print what would change
  --no-skill  Do not install or update the skill (or IKARITA_NO_SKILL=1)
  --json      Print the result and the map data as one JSON document
  -h, --help  Show this help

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
5. Exit 0 when each map file is the same and no file is in a group. Else
   exit 1.

`check` has no check 1 or 2 of the safety rule and never stops with
`map-folder-blocked`. When `docs` or `docs/ikarita` is a symbolic link
or another git repository, no file there is a file of ikarita (`09a`):
`check` prints that the repository has no map yet, or puts each such
file in `foreign`, and exits 1. A file under a symbolic link or in
another git repository inside `docs/ikarita/` is in `foreign` too.

`check` writes nothing in the working folder and never changes the index.
It reads no git history, so a CI job with only the last commit can run it
(D69). In CI, the job of `11c` runs `ikarita check` at each push and each
pull request; exit 1 and exit 2 both make the job red. CI does not repair
the map (D68).

## The text output

The map is current:

```text
The map in docs/ikarita/ is current: 33 files.
```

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
([The commands: JSON and messages](/spec/10d-commands-output.md)).

When the README is older than the tool, `check` prints the note
`map-older` of `11c` to standard error (not for a build from source,
which keeps the older version: `11c`, "The builds"), exits 1, and the README is in the
group `different`. The other files are compared as usual.

## The help

```text
Fail when docs/ikarita/ is not the map of the code.

Usage: ikarita check [--json]

Makes the map of the working folder in memory and compares it with the
files in docs/ikarita/, byte for byte. Writes nothing. Run it in CI at
each push and each pull request.

Options:
  --json      Print the result as one JSON document
  -h, --help  Show this help

Exit codes: 0 the map is current, 1 the map is not current, 2 the check
could not run.

Examples:
  ikarita check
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
