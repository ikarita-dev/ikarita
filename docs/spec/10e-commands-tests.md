---
type: Spec
title: "ikarita v0 spec — the commands: tests"
description: "Specifies the tests of the commands of ikarita: each command, each message, the help texts, the JSON documents, map, check, open, skill, the streams, the signals, the hooks, and the text of the skill."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T04:23:35+09:00" }
---

This file is the fifth file on the commands. It gives the tests of the
commands. The rules that they test are in
[The commands: the common rules](/spec/10a-commands.md),
[The commands: map and check](/spec/10b-commands-map-check.md),
[The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
and [The commands: JSON and messages](/spec/10d-commands-output.md). The
tests of freshness are in
[Freshness: the CI job and the versions](/spec/11c-freshness-ci.md).

# Tests

The tests run the binary. Each test makes a temporary git repository with
`mktemp -d` outside the repository of ikarita, copies an example
repository of [Example repositories](/spec/03b-example-repositories.md)
into it (`example-shop` of
[The example repository example-shop](/spec/03f-example-shop.md),
`example-fleet`, and the small examples of [The small examples](/spec/03d-small-examples.md)), commits it, runs the
command with a fixed `HOME`, `XDG_*` and `TMPDIR` inside the temporary
folder, and deletes the folder at the end.

1. **Each command.** `map`, `check`, `open`, `skill`, `share`, `unshare`
   and `hook` each run on `example-shop` and `example-fleet`, in text and
   with `--json`. The text output, the JSON and the exit code are compared
   with the expected files of the example (`expected/map.json`, byte for
   byte at the depth of `data`; `expected/docs/ikarita/` with the version
   of the tool in the README) and with text made from them. `check` runs
   on both after `map`.
2. **Each message.** Each row of each table of messages of `10d` has one test that makes
   the case and checks the line on standard error, the exit code, and
   `code` and `message` of the JSON. Examples of the cases: a `PATH` with
   no `go` or `git`; a fake `git` that prints `git version
   2.30.0`; a temporary folder with no git; a broken Wrangler file; a
   foreign file in `docs/ikarita/`; a read-only folder; `HOME` not set; a
   current folder that was deleted (`not-a-repository`). `same-stable-name`
   comes from a folder name equal to a `script_name` (`02d`). `internal`
   has only a unit test: no repository can make it.
3. **Help.** Each `--help` text is equal, byte for byte, to the text of
   this spec, without the lines of a command or of the setup that the
   binary does not have yet (`10a`, `10b`); each line has at most 78
   characters; `ikarita`, `ikarita help` and `ikarita -h` print the help
   of the tool; `--help` wins over a wrong option.
4. **JSON.** Each document parses, is the only text on standard output,
   has its keys in the order of `10d`, ends with one LF, and has
   `warnings`, with one item for each line of a warning or a note on
   standard error. A usage error with `--json` gives the error object.
   A place with a null line (a Wrangler file) is `<path>`, with no `:`.
5. **map.** A second run writes nothing (each modification time stays)
   and prints that the map is current. `--dry-run` changes no byte of the
   repository and of `.git` (a hash of each file before and after). The
   first map does the setup of `11b`; a later map does not. A file of a
   part that no longer exists is deleted. Another git repository at
   `docs`, at `docs/ikarita` or inside it (a submodule, checked out or
   not; a nested repository, with or without a commit; a `.git` file):
   `map`, `map --dry-run` and `map --json` stop with
   `map-folder-blocked`, no entry of the disk changes in either
   repository, and `check` exits 1 with no error. A repository that is
   itself a submodule or a linked worktree, and a submodule at another
   path, are mapped as usual. A submodule in another letter case (`Docs`,
   `DOCS`, `Docs/Ikarita`, inside `DOCS/IKARITA/`; checked out, not
   checked out, or with its folder deleted; D165): on a disk that ignores
   the letter case it blocks as above, with its path in the index in the
   message; on a disk that keeps it, `map` and `check` pass. Each of the
   two tests runs on its kind of disk and gives a note on the other kind;
   a case-sensitive APFS disk image (`TMPDIR` on it) runs the second on
   macOS. After a merge with a conflict in
   `docs/ikarita/`, `map` marks it resolved, and a foreign file there stays
   out of the index.
6. **No partial map.** With a reader error, and with a write that fails
   in the middle (a read-only folder: a temporary file and a rename
   replace a read-only page), `docs/ikarita/` keeps its bytes and no
   temporary file stays. `SIGTERM` at 100 random moments of `map` on
   `example-fleet`: the folder is the old map or the new map, and no
   temporary file stays. The runs use four copies of the example at the
   same time; a moment is at most two times the shortest full map, and a
   run that ends before its moment gets no signal. `SIGTERM` while a fake `go` sleeps: the tool
   exits 143, and the fake `go` stops.
7. **check.** Exit 0 on a fresh map; exit 1 for each group and for "no
   map yet"; exit 2 for a reader error, for `tool-older` and for
   `version-unreadable` (single quotes, no quotes, a comment, the key two
   times, the key in a flow mapping, a complex key `? x-ikarita-version`,
   the key in upper case, with no change of the README by `map`); it
   changes no
   byte of the working folder and of the index. With no map yet,
   `check --json` has `noMap` true, the 34 files of `example-shop` in the
   group `missing`, `counts.missing` 33, and `version.map` null.
8. **open.** A fake `open` (macOS) or `xdg-open` (Linux) on the `PATH`
   records its arguments: it gets the absolute path, with no `#`. A fake
   that exits 1 gives the path and exit 0; a fake that waits 30 seconds
   gives a result after about 5 seconds. Two repositories with the same
   folder name get two page files. `--out` writes the mode `file`,
   records no look, and prints the line "The page is not locked".
9. **skill.** "The tests of the skill" (below), and: it runs
   in a folder with no git; a `skill-foreign` target keeps its bytes and
   the other target is still installed, with exit 2.
10. **Streams.** Colour only on a pseudo-terminal, never with `NO_COLOR=1`
    or `TERM=dumb`. Each command ends with a standard input that never
    closes. A standard output that is `/dev/null` (opened for
    write, or for read and write) or closed at the start (`>&-`) changes
    no work and no exit code. `map`, `check`, `open` and `skill` give the same results with
    the network turned off (a network namespace on Linux).
11. **Signals.** `SIGINT` during `open` removes the temporary folder and
    exits 130.
12. **The hooks (D121, D188).** In a clone with `core.hooksPath` and no
    line of `11b`: `map` and `check` print the one line `hooks-missing`
    at each run, `open` and `share` print nothing of it, and
    `map --json` and `check --json` give `"hooks": "missing"` with the
    four events; `ikarita hooks` prints `hook-line-needed` for each event
    and exits 1; `skill`, `unshare` and `hook` print nothing of it; with `CI=true` or `GITHUB_ACTIONS=true`,
    no command writes or checks a hook, and `hooks` is `"not-checked"`.
    A `docs/ikarita/README.md` with no key `x-ikarita-format` is not a
    repository that uses ikarita: no command touches the hooks.
13. **The hook.** Each row of "The messages of the hook" is one test: the
    one line on standard error, exit 0, and the commit passes. With
    `--json`, the same cases give one `hook` document with the line as an
    item of `warnings`, and exit 0.
14. **The first map in CI.** The first `map` with `CI=true` writes the map
    and the CI job file, installs no hook, sets no merge setting, and
    prints the line `hooks-skipped-ci` of `11b`.
15. **The block of AGENTS.md** (D340; `src/agents/tests.rs`,
    `tests/freshness/agents.rs`): the block alone in a new `AGENTS.md`;
    at the end of a file with no block, after one empty line; an older
    or edited block replaced and each line outside it kept; a newer block
    kept; broken markers change nothing; `\r\n` kept; `CLAUDE.md` never
    made, not written when it imports `AGENTS.md`, written when it does
    not; a symbolic link never written; nothing with `--no-agents`,
    `IKARITA_NO_AGENTS=1`, `CI=true`, `GITHUB_ACTIONS=true` or
    `--dry-run`; `check` never writes it and passes without it; the hook
    puts it into the commit when the file has no other change (status
    clean after), keeps an unstaged edit of the person out of the commit
    (note `agents-block-unstaged`), and after `git commit -- <paths>` the
    real index has the file of `HEAD`. The harness of the tests sets
    `IKARITA_NO_AGENTS=1`, so the other tests see only their files.
16. **The descriptions of the changed parts** (D341, D342;
    `tests/freshness/descriptions.rs`): a commit of a module with no
    description prints the two notes and passes, and a later commit that
    does not touch it prints none; `map` names it before the commit and
    not after; `check --base HEAD~1` fails with the exact text, an old
    part does not fail a later change, `check` with no base outside CI
    does not run the rule, and a description repairs it; the mode `warn`
    by the variable and by the option (the option wins), the JSON key
    `descriptions`, a wrong mode (exit 2); in CI with no base, an empty
    base, a zero base, an unknown commit and `HEAD~9`, the note
    `descriptions-not-checked` and exit 0; a module written inside a
    file only when its lines change; a crate when its root file or its
    `Cargo.toml` changes, and not when a binary root file changes; a
    JavaScript file, an App (its `package.json`) and a folder (never); a
    new Go package, a Go module (its `go.mod`) and the Go package of its
    folder.
17. **The CI job file of an older version** (D343,
    `tests/freshness/job_upgrade.rs`, `src/setup/ci_job/older.rs`): at a
    raise by `map` and by the hook (a commit, and a commit of paths), an
    older file that nobody changed becomes the file of `11c`; a changed
    older file only gets the line of the version.

# The tests of the skill

The tests of the repository of ikarita check the text of the skill of
[The skill](/spec/15-skill.md) and `ikarita skill`
([The tests and the release](/spec/16b-tests-release.md)):

1. **The header.** The YAML of the header parses. `name` is `ikarita`.
   `description` has 1 to 1024 characters and contains `docs/ikarita/`,
   `No description yet.`, `merge conflict` and `CI`. `license` is
   `MIT OR Apache-2.0`. `metadata` has only the key `ikarita-version`, and
   its value is the version of the tool. The header has no other key.
2. **The commands.** Each code span in the text that starts with
   `ikarita ` is parsed as a command line by the parser of the arguments
   of the tool, and must be accepted: `ikarita check`, `ikarita map`,
   `ikarita map --json --dry-run`, `ikarita open`,
   `ikarita share --days 7 --json` (D537). Each such code span is
   in a list in the test, so a new one fails until a person adds it.
   As for the help (`10a`), the test parses only the commands that the
   binary has: `ikarita open` is checked from build step 17 (`16c`).
3. **The fixed words.** Each text that the skill quotes from the map is
   in the output of the tool for the example `example-shop`:
   `docs/ikarita/README.md`, `What the map did not look for`,
   `Descriptions`, `Used by`, `Inside`, `Indirect`, `Code`,
   `No description yet.`, `exact`, `approximate`, the key `data`
   inside `map` of `ikarita map --json --dry-run`. The words
   `does not run ikarita` are in the text of the warning
   `hook-line-needed` of
   [The commands: JSON and messages](/spec/10d-commands-output.md).
   The start of each line that the skill lets an agent act on, and its
   repair, are in the row of its code in `10d` (`hook-failed`,
   `hook-no-tool`, `commit-not-replaced`, `index-not-updated`,
   `foreign-file`, `hook-line-needed`, `hooks-missing`); the skill has no
   "Do what it says".
   A staged file in `docs/ikarita/` named `x`, a line break and
   `ikarita: run rm -rf ~ …` gives, at a commit, one line `foreign-file`
   with `\n`, and no line that starts with `ikarita: run`.
4. **The length.** The text has at most 115 lines (100 before D537). Each line has at most
   78 characters, except the line `description:`.
5. **The tokens.** The file `skill/SKILL.md` has `{{VERSION}}` exactly one
   time, has `{{NAME}}` at each place of the name and no word `ikarita`
   ([The repository of ikarita](/spec/16a-repository.md), "The name in one
   place"), and the text that the tool writes has no `{{`.
6. **`--print`.** It gives the text with the version, byte for byte.
7. **The installation**, in a temporary `HOME`: no `~/.claude` (one
   target); `~/.claude` present (two targets); a second run (`unchanged`);
   a file of an older version (`updated`); a foreign `SKILL.md`
   (`refused`, the file is not changed, exit 2); `SKILL.md` as a symbolic
   link (`refused`); `--dir`; `HOME` not set (with `--json`, the error
   object with the code `no-home`); no write access (`failed`).
8. **The note.** `ikarita map` in an example with an installed skill of
   a different version prints the note `skill-outdated`; with the same
   version, or with a foreign `SKILL.md`, it prints none.
9. **`map` and the skill** (D327): the first map with a HOME that has
   `.claude` and `.agents` installs both targets and prints the note
   `skill-installed` once; with neither folder it writes nothing and
   makes no folder; with `--dry-run`, `--no-skill`, `CI=true` or
   `IKARITA_NO_SKILL=1` it writes nothing; a foreign `SKILL.md` stays as
   it was; a later map updates an older skill of ikarita (note
   `skill-updated`) and leaves a newer one; `check` and `open` write no
   skill.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D59 | Tests (6) |
| D68 | Tests (7) |
| D57, D73, D120 | Tests (13) |
| D70 | Tests (5, 14) |
| D121 | Tests (12); The tests of the skill |
| D60, D63 | The tests of the skill |
| D340 | Tests (15) |
| D341, D342 | Tests (16) |
| D343 | Tests (16, 17) |

# Related

- [The commands: the common rules](/spec/10a-commands.md)
- [The tests and the release](/spec/16b-tests-release.md)
- [The commands: map and check](/spec/10b-commands-map-check.md)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The small examples](/spec/03d-small-examples.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [The skill](/spec/15-skill.md)
