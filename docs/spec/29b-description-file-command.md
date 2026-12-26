---
type: Spec
title: "ikarita spec 29b — the description file: the command ikarita describe, the check and the agents"
description: "No choice, the command ikarita describe and its options, the rule of the check and the hook, the block of AGENTS.md and the skill, and what happens when two branches change a description file. The second of three files. Built on 2026-12-23."
tags: [ikarita, spec, descriptions, description-file]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T12:30:13+09:00" }
---

This file is the second of three files on the description file. It says how people and agents write the file. The owner accepted the
design on 2026-12-23, and it is built. The rows D513 to D527, D547 to
D549 and D590 to D596 are in [the decisions](/decisions.md).

| File | What it specifies |
| --- | --- |
| [29a](/spec/29a-description-file.md) | The problem, the file, the entries, the hash of the code, the sources, old text, the map folder, moves and removals |
| [29b](/spec/29b-description-file-command.md) | No choice, `ikarita describe`, the check, the hook and the agents, merges |
| [29c](/spec/29c-description-file-page.md) | Edit and Commit in the page, the local server, the size, the tests, the order of work, what is out of scope |

# There is nothing to choose

(D590, the owner on 2026-12-23) The first form of this file had a value
`template = "file"` and a row in the template view of 23a. The owner
removed the choice: a person who opens a new map must not have to decide
where text goes before one text exists.

- The template view, `ikarita template`, the button `! No template`, the
  preview and the keys `template` and `custom` are gone.
- **An old `ikarita.toml` breaks nothing.** `map` and `check` print one
  note `settings-key-old`; the other commands and the hook say nothing.
  The tool never writes `ikarita.toml` now.
- **`ikarita template`** prints the error `command-removed` with the
  command to use, exit 2. A later release removes this message.
- A file comment that a custom template of an older release made is read as
  each other comment: its fixed words are part of the text (19b).

# The command `ikarita describe`

The command writes, removes and lists the entries. An agent never edits a
description file by hand; a person can.

```
ikarita describe <part> <text> [--by <actor>] [--dry-run] [--json]
ikarita describe <part> --remove [--dry-run] [--json]
ikarita describe --stale [--json]
ikarita describe --import [--dry-run] [--json]
ikarita describe --prune [--dry-run] [--json]
```

- **`<part>`** is a stable name (it has a `:`) or a path from the root of
  the repository. A path gives the part whose `code` is that file and
  that has no `span`, or the App or folder part whose folder it is; a part
  whose own name is the path comes first. A path of
  two parts or more is the error `describe-ambiguous`, which lists their
  stable names; a path or name of no part is `describe-unknown-part`.
- **`<text>`** is the text; `-` reads it from standard input (for a text
  of more than one line). An empty text, a text with no first sentence or
  a text over 2 000 bytes is `describe-bad-text` (exit 2).
- **`--by`**: when standard input and standard output are terminals, the
  default is `human:<user.name>` (`human` when git has no name). Else
  `--by` is required, and its absence is `describe-by-missing` (exit 2):
  an agent or a script is the writer, so it must name itself. The skill
  tells agents to pass `<tool>/<model>`.
- **The write**: the tool reads the map of the working folder (as `map
  --dry-run`), computes the hash, takes the commit of `HEAD`, writes the one description file to a
  temporary file in its folder and renames it over the old file (as
  `ikarita.toml`, 23b). It writes no page of the map; the hook does that
  at the commit.
- **Same text, same hash**: no write, and the line `ikarita: the
  description of <label> is already this text.` (exit 0). **Same text,
  new hash**: the tool writes the new `code`, `by`, `at` and
  `commit`. So an agent
  records that the text still fits the new code with the same command.
- **The last line** names the file: `ikarita: wrote the description of
  <label> in <file>. Commit it with your change.`
  For a file that git ignores, it says that the text stays on this
  computer (29a, D593).
- **`--remove`** removes the entry of the part. It also takes the stable name
  of an entry whose part is not on the map (D985).
- **`--stale`** lists each entry whose `code` is not the hash of the code
  now: the label, the file, `by` and `at`. Information only: exit 0, also
  when the list is not empty.
- **`--import`** copies each doc comment of a part with no entry into the
  file, with `by = "unknown"`, `at` = the time of the commit that last
  changed the comment (the age of D53; the time now when it is not
  committed) and `code` = the hash now. It never changes a code file:
  removing the comments stays the choice of the team. The hash leaves out
  comments (29a, D595), so the texts stay current when the comments go.
- **`--prune`** removes each entry whose stable name is not a part of the
  map now ("Moves and removals"). While ikarita cannot read a manifest, it
  removes nothing, and the error `describe-prune-unread` (exit 2) lists the
  names (D985).
- **`--dry-run`** prints what the command would write and writes nothing.
  **`--json`** prints one object with `written`, `file`, `entries` (or
  `stale`) and the notes, as the other commands (10d).
- Each error has a code of 10d, one line, and the next step.

# The check, the hook and the agents

**Which parts count** (D342 stays): only a code part that the change
touches, and that is not a folder (and 28a: a part with the fact `files`
needs no description). A part whose description file git ignores does not
count (D593).

- A part counts as described when it has an entry **or** a doc comment
  (confirmed by the owner on 2026-12-23). Existing comments are not
  punished: a team does not have to move each comment at once, and
  `describe --import` copies them when the team wants.
- The hook line keeps its start, so an agent acts on it (D344):
  `ikarita: no description: src/orders/reminders.ts. Run: ikarita describe src/orders/reminders.ts "<what it does>" --by <you>`
- **`ikarita check` in CI only warns by default** (D594):
  `warning: no description: src/orders/reminders.ts. Run: ikarita describe …`,
  and the exit code does not change. A team that wants the rule writes it
  in `ikarita.toml`; then the line starts with `error:` and the exit code
  is 1:

```toml
[descriptions]
required = true
```

  The option `--descriptions <fail|warn>` wins, then the variable
  `IKARITA_DESCRIPTIONS`, then the file.
- **The block of `AGENTS.md`** (D340) has one text, in
  [10b](/spec/10b-commands-map-check.md): run `ikarita describe` with the
  tool and the model, never add description comments to code files, never
  edit `docs/ikarita/` by hand.
- **The skill** has one way in "Write a missing description", and a line
  for the `describe-*` errors. It needs no rule for each language, so it
  has 102 lines (at most 115, D537).
- **The README of the map**, section "Descriptions": `The description of
  a part is its entry in docs/ikarita/descriptions/, else its doc comment
  in the code.` The count line stays.

# Two branches

**No merge driver for the description files in this release**
(confirmed by the owner on 2026-12-23).

- The entries are sorted by stable name, with one empty line between two
  entries. So two branches that add or change different entries change
  different lines, and the normal merge of git joins them with no
  conflict in most cases.
- The merge driver of the map folder (11d) already gives the normal text
  merge of git to each file that is not a map file (09a, "Which files are
  files of ikarita"). A description file is not a map file, so the driver
  and `docs/ikarita/.gitattributes` do not change.
- **A conflict** (both branches changed the same entry, or added two
  entries next to each other) has the normal markers of git. The skill
  (it already covers conflicts in `docs/ikarita/`) says: keep the text
  that says what the part does now, remove the markers, run `ikarita
  map` (a bad file gives `descriptions-bad` with the line), and commit.
- **Later, if conflicts are a real problem**: a merge entry by entry in
  the driver (D523, "later").

# Related

- [29a — the description file](/spec/29a-description-file.md)
- [29b — the command and the check](/spec/29b-description-file-command.md)
- [29c — the page, the size, the tests and the decisions](/spec/29c-description-file-page.md)
- [23a — description templates](/spec/23a-description-templates.md)
- [23b — the local server](/spec/23b-local-server.md)
- [09a — the committed map](/spec/09a-committed-map.md)
- [Decisions](/decisions.md)
