---
type: Spec
title: "ikarita spec 29b — the description file: the template view, the command ikarita describe, the check and the agents"
description: "The choice Description file in the template view, the command ikarita describe and its options, the rule of the check and the hook in file mode, the block of AGENTS.md and the skill, and what happens when two branches change a description file. The second of three files. A draft: the owner has not accepted it."
tags: [ikarita, spec, descriptions, description-file]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T15:30:00+09:00" }
---

This file is the second of three files on the description file. It says how people and agents write the file. It is a
draft: the owner has not accepted the spec as a whole. The proposed rows
D513 to D527 are in [29c](/spec/29c-description-file-page.md),
"Proposed decisions"; the owner confirmed the rows marked so on
2026-12-23.

| File | What it specifies |
| --- | --- |
| [29a](/spec/29a-description-file.md) | The problem, the file, the entries, the hash of the code, the sources, old text, the map folder, moves and removals |
| [29b](/spec/29b-description-file-command.md) | The choice in the template view, `ikarita describe`, the check, the hook and the agents, merges |
| [29c](/spec/29c-description-file-page.md) | Edit and Commit in the page, the local server, the size, the tests, the order of work, the proposed decisions D513 to D527, what is out of scope |

# The choice in the template view

`ikarita.toml` (D346) gets one more value of `template`: **`file`**.

```toml
[descriptions]
template = "file"
```

The template view (23a) shows the choices of the repository:

| Repository | Choices |
| --- | --- |
| With JavaScript or TypeScript parts | Description file, Doc comment, Plain comment, Custom |
| With only Rust, Go, Ruby, components or Wrangler | Description file, Doc comment |

- So each repository has two real choices or more. The screen with one
  choice of D352 (one radio button, Save off) goes away.
- **Description file** shows its form in the row:
  `docs/ikarita/descriptions/…`. Its preview in the card shows the entry
  as the tool will write it, in green, and the path of the file, in
  place of the top of the code file.
- The title of the section is `Choose where descriptions go`. The green
  line is `Agents will write the description of each part they change
  here.` Nothing else changes in the view (23a).
- `ikarita template file` writes the choice with no question, as the
  other names (D358).
- **`Description file` is the first row**, because it changes no code
  file and works the same for each language. No choice is picked before
  the person picks one (D355: an agent never chooses). Confirmed by the
  owner on 2026-12-23.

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
  the repository. A path gives the part whose `code` is that file and that
  has no `span`, or the App or folder part whose folder it is. A path of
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
  --dry-run`), computes the hash, writes the one description file to a
  temporary file in its folder and renames it over the old file (as
  `ikarita.toml`, 23b). It writes no page of the map; the hook does that
  at the commit.
- **Same text, same hash**: no write, and the line `ikarita: the
  description of <label> is already this text.` (exit 0). **Same text,
  new hash**: the tool writes the new `code`, `by` and `at`. So an agent
  records that the text still fits the new code with the same command.
- **The last line** names the file: `ikarita: wrote the description of
  <label> in <file>. Commit it with your change.`
- **`--remove`** removes the entry of the part.
- **`--stale`** lists each entry whose `code` is not the hash of the code
  now: the label, the file, `by` and `at`. Information only: exit 0, also
  when the list is not empty.
- **`--import`** copies each doc comment of a part with no entry into the
  file, with `by = "unknown"`, `at` = the time of the commit that last
  changed the comment (the age of D53; the time now when it is not
  committed) and `code` = the hash now. It never changes a code file:
  removing the comments stays the choice of the team.
- **`--prune`** removes each entry whose stable name is not a part of the
  map now ("Moves and removals").
- **`--dry-run`** prints what the command would write and writes nothing.
  **`--json`** prints one object with `written`, `file`, `entries` (or
  `stale`) and the notes, as the other commands (10d).
- Each error has a code of 10d, one line, and the next step.

# The check, the hook and the agents

**The rule of D342 stays**: only a code part that the change touches, and
that is not a folder, counts (and 28a: a part with the fact `files` needs
no description).

- **After `template = "file"`**, a part counts as described when it has
  an entry **or** a doc comment (confirmed by the owner on 2026-12-23).
  Existing comments are not punished: a team does not have to move each
  comment at once, and `describe --import` moves them when the team
  wants.
- The hook line keeps its start, so an agent acts on it (D344):
  `ikarita: no description: src/orders/reminders.ts. Run: ikarita describe src/orders/reminders.ts "<what it does>" --by <you>`
- `ikarita check` in CI: `error: no description: src/orders/reminders.ts. Run: ikarita describe …` (exit 1), and
  `IKARITA_DESCRIPTIONS=warn` still makes it a warning (D342).
- **The block of `AGENTS.md`** (D340, D355) after `template = "file"`:
  "When a part that you change has no description, or its description no
  longer says what it does, run `ikarita describe <path> "<what it does>"
  --by <your tool/model>`. Never add description comments to code files.
  Never edit `docs/ikarita/` by hand."
- **The skill** gets the same rule as a third case of "Write a missing
  description", and a line for `describe-*` errors. It stays at most 100
  lines (D344): in the case `file`, the rules of each language do not
  apply, and the text says so in one line before them.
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
