---
type: Spec
title: "ikarita spec 29a — the description file: descriptions outside the code"
description: "How a team keeps the description of each part in a file of docs/ikarita/descriptions/ in place of a comment in the code: the problem, the file and its entries, the hash of the code, the order of the sources, the choice in the template view, the command ikarita describe, the rule of the check, AGENTS.md and the skill, the move of an entry when a part moves, and the merge of two branches. A draft: the owner has not accepted it."
tags: [ikarita, spec, descriptions, description-file]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T14:47:48+09:00" }
---

This file is the first of two files on the description file. It is a
draft: the owner has not accepted it. The proposed rows D513 to D527 are
in [29b](/spec/29b-description-file-page.md), "Proposed decisions".

| File | What it specifies |
| --- | --- |
| `29a` (this file) | The problem, the file, the entries, the hash of the code, the sources, the template view, `ikarita describe`, the check, the agents, the moves, the merges |
| [29b](/spec/29b-description-file-page.md) | Edit and Commit in the page, the local server, the size, the tests, the order of work, the proposed decisions, the open questions, what is out of scope |

# The problem

Today the description of a part is its doc comment in the code (D52). The
owner (2026-12-23) gave two reasons to keep it outside the code:

1. **Teams.** A comment at the top of each file is a rule for each person
   of the team. One person can choose ikarita; the others must then
   accept a comment in each file that they touch. A team must be able to
   use ikarita with no change to the code files.
2. **Old text from a weaker model.** An agent reads the comments in a
   file before it changes the file. A comment that an older and weaker
   model wrote can mislead a stronger model. The text does not say who
   wrote it, or for which version of the code.

The description answers question 2 of the [brief](/brief.md) ("What does
each part do?"). A wrong or old description gives a wrong answer. A file
of descriptions keeps the answer, and adds who wrote it, when, and for
which code. So a reader (a person or a model) can see how much to trust
it.

**Nobody must check a description** (the owner, 2026-12-23). The map
never asks a person to confirm a text, and `ikarita check` never fails
because a text is old. The map only shows, in one quiet line, that the
code changed after the text ("Old text" below).

# The description file

## Where

- **One file for each App**, in `docs/ikarita/descriptions/`. Its path is
  the path of the page of the App in the committed map (09a, D150), with
  `.toml` in place of `.md`: the App `crate:shop-api` has its page at
  `docs/ikarita/crate/shop-api.md`, so its descriptions are in
  `docs/ikarita/descriptions/crate/shop-api.toml`.
- **The parts with no App** (a data store, a job, an outside service, a
  web address, a content folder of 28a, a Worker with no App) are in
  `docs/ikarita/descriptions/top.toml`. No page of the map has this path,
  because each page of a part is in the folder of its kind.
- An entry of a part inside an App is in the file of the App that holds
  it, at any depth (the App of its `parent` chain).
- No file has no entry: when the last entry goes, the tool deletes the
  file.
- A folder box (D250) is not a part. It has no stable name and no entry
  (see open question 5 in 29b).

## Why one file for each App

| Choice | Files | Merge conflicts |
| --- | --- | --- |
| One file for the repository | 1 | Many: each branch changes the same file |
| **One file for each App** | One for each App, plus `top.toml` | Few, and the merge driver merges entry by entry ("The merge of two branches") |
| One file for each part | One for each part, next to one page for each part | None, but the folder doubles |

## The entry

```toml
# The descriptions of the parts of shop-api. Write them with: ikarita describe

["crate:shop-api"]
text = "The REST API of the shop: orders, refunds and the admin."
by = "human:<git user.name>"
at = 2026-12-02T09:15:00+09:00
code = "sha256:91c0d2e4b7aa1f03"

["module:shop-api::refunds"]
text = """
Refunds an order: checks the payment state, asks the payment service,
and writes the refund to the database."""
by = "claude-code/claude-opus-5-5"
at = 2026-12-23T11:40:00+09:00
code = "sha256:3f9a07c21be8d644"
```

| Key | Value |
| --- | --- |
| the table name | the stable name of the part (02d) |
| `text` | the description, Markdown, one line or more; the first sentence is the summary of the box (D52) |
| `by` | who wrote the text: `human:<name>` for a person, or `<tool>/<model>` for an agent (the form of OKF `generated.by`), or `unknown` (`--import`) |
| `at` | when the text was written: RFC 3339 with the offset of the clock of the writer, to the second |
| `code` | the hash of the code of the part when the text was written ("The hash of the code") |

- **The text** follows the rules of a doc comment: the tool makes it
  uniform (`uniform` of `crates/core/src/describe.rs`: LF, no spaces at
  the end of a line, no empty line at the start or the end), and it must
  have a first sentence (`first_sentence`). At most 2 000 bytes.
- **`by` and privacy.** `human:<name>` takes `user.name` of git. The same
  name is already in each commit of that person, so the file adds no new
  fact. The tool never writes an e-mail address.
- **A key that this version does not know** stays in its entry, after the
  known keys, in byte order, with the note `descriptions-key-unknown` (a
  newer tool may write it).
- **A bad file** (TOML that does not parse, an entry with no `text`, a
  `text` with no first sentence) is the error `descriptions-bad` with the
  file and the line, for each command that reads it; the map is not
  written. The same rule as `settings-bad` (23a).

## The written form and the round trip

The tool writes one form only, so that two writes of the same entries
give the same bytes:

1. the comment line of the example, with the label of the App (for
   `top.toml`: `the parts with no App`);
2. the entries in byte order of the stable name, one empty line between
   two entries;
3. in each entry: `text`, `by`, `at`, `code`, then the unknown keys;
4. `text` on one line as a basic string when it has no line break, else
   as a multi-line basic string that starts on a new line;
5. LF line ends; `.gitattributes` of the map folder (09a) already gives
   `text eol=lf` to each file of `docs/ikarita/`.

**Round trip.** For each file `x` that the tool wrote,
`write(read(x)) == x`, byte for byte. A comment or an order that a person
wrote by hand is not kept: the first write gives the written form, and
each write after it gives the same bytes. A test checks the fixed point
(29b, "The tests").

## The hash of the code

`code` says which code the text describes. The tool computes it the same
way for each language. It builds a list of lines, in this order, and
`code` is `sha256:` with the first 16 hexadecimal digits of the SHA-256
of the list (64 bits are enough to see a change; it is not a safety
check):

| Line | When |
| --- | --- |
| `file <path> <sha256 of the bytes>` | for each path in `files` of the part (02b), in byte order |
| `lines <path> <first>-<last> <sha256 of the lines>` | when the part has a `span` (a module written inside a file, D118) |
| `part <stable name>` | for each part directly inside it, in byte order |
| `fact <name> <value>` | for each fact of the part, in the order of 02a |

- Before a hash, each CR LF and each CR in the bytes becomes LF, so a
  clone on Windows gives the same hash.
- **So:** a file part changes its hash at each change of its file. An
  App or a crate changes its hash when its own files change (its
  `Cargo.toml`, `package.json`, root file) or when a part comes inside it
  or goes; not at each change of a file of a part inside it. A data store
  changes its hash when its facts change. A content folder (28a) changes
  its hash when one of its files changes.
- The hash comes from the files of the tree that the command reads (the
  working folder, the index in the hook, the commit in CI), so the
  committed map depends only on the commit (D69).

# The order of the sources

A part can have up to three texts. The **summary** of the box is the
first sentence of the first one in this order:

1. its entry in the description file;
2. the order of D117 for the rest: for an App, the `description` of its
   manifest (`Cargo.toml`, `package.json`, the `summary` of a gemspec),
   then its doc comment; for each other part, its doc comment.

- **The card names the source of each text** that the part has, as it
  does today for a crate (D117, D147): `From the description file`,
  `From Cargo.toml`, `From the doc comment`. With one text only, the card
  shows the text with no label, as today. See open question 4 in 29b.
- The page of the part in the committed map shows the same texts, with
  the same labels.
- A change of the description file never makes a part "changed": no part
  owns the files of `docs/ikarita/` (02b, D126).

# Old text

When the `code` of an entry is not the hash of the code now, the card and
the page of the part show one quiet line under the text:

> Written by claude-code/claude-haiku-4-5 on 2026-03-01. The code changed after this text.

When the hash is the same, the line is `Written by <by> on <date>.`,
also quiet. The date is the date of `at`, as written.

- This line takes the place of the age of the description (D53) for a
  text that comes from the description file. The age from the history of
  git stays for a doc comment.
- **"Description not updated"** (D53) in the change view: a part with an
  entry has this mark when the part changed between the two points and
  its entry at the end point has a `code` that is not the hash of the code
  at the end point. So it is exact, with no history of git.
- **It never fails a check, and nobody must act on it.** It is
  information for the reader. An agent that changes the part writes the
  text again (`ikarita describe`), as it keeps a doc comment current
  today (D58); the same text written again records the new hash.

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
- No choice is picked before the person picks one (D355: an agent never
  chooses). See open question 3 in 29b for the order of the rows.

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
  an entry **or** a doc comment (see open question 1 in 29b). Existing
  comments are not punished.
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

# The map folder and its files

`docs/ikarita/` holds the files of ikarita (09a) and, now, the
description files. A description file is a third kind of file:

- It is a file `descriptions/<…>.toml` whose first line starts with
  `# The descriptions of the parts of `. Its kind is **description file**,
  not foreign: `map` never deletes it, `check` does not put it in
  `foreign`, and no warning `foreign-file` names it. This changes D150
  for these files only.
- `map` reads it; it writes it only for "Moves and removals" below.
- A file in `descriptions/` that has another first line, or another
  extension, stays a foreign file (09a).
- The second line of `docs/ikarita/.gitattributes` (09a) becomes `#
  ikarita writes the files of this folder. Do not edit them by hand;
  write descriptions with ikarita describe.` The merge driver of
  `merge=ikarita` covers the description files ("The merge of two
  branches").

# Moves and removals

A stable name comes from the path of the part or from its name in the
code (02d). When a file moves or gets a new name, the part can get a new
stable name, and its entry must follow it.

- **The hook `pre-commit`** compares the index with `HEAD`, with the
  renames of git (`git diff --cached --name-status -M HEAD`):
  1. for each part of `HEAD` with an entry whose file the index renames,
     and a part of the index at the new path with the same kind: the
     entry goes to the new stable name, with its `text`, `by`, `at` and
     `code` as they are (the next `describe` writes a new hash);
  2. for each part of `HEAD` with an entry that is not on the map of the
     index and that no rename explains: the entry is removed.

  The hook writes the description files that change and adds them to the
  index with the map files (11a). It never adds another file.
- **`ikarita map`** in the working folder does the same between `HEAD`
  and the working folder.
- **`ikarita check`** in CI never writes. An entry whose stable name is
  not a part is the warning `description-orphan` with the key and `Run:
  ikarita describe --prune` (exit as before: it never fails).
- So the committed pages depend only on the commit (D69): the moves are a
  write of an input file at the commit, as the hook writes the map.

# The merge of two branches

The merge driver of the map folder (11d) keeps the current page for a map
file and gives the normal text merge to a foreign file. For a description
file it merges **entry by entry**:

1. It reads the three versions (the base, the current branch, the other
   branch).
2. For each stable name: when only one branch changed the entry (added,
   changed or removed), that change wins. When both made the same change,
   it is kept.
3. When both branches changed the same entry in different ways, the
   driver writes the normal text merge of git for the whole file (with the
   conflict markers) and exits 1, so nothing is lost.
4. Else it writes the merged entries in the written form and exits 0.

A file that does not parse in one version also gets the normal text merge.
The skill (it already covers conflicts in `docs/ikarita/`) says: keep the
text that says what the part does now, remove the markers, run `ikarita
map`, and commit.

# Related

- [29b — Edit and Commit in the page, size, tests, decisions](/spec/29b-description-file-page.md)
- [23a — description templates](/spec/23a-description-templates.md)
- [23b — the local server](/spec/23b-local-server.md)
- [09a — the committed map](/spec/09a-committed-map.md)
- [11d — merges](/spec/11d-freshness-merges.md)
- [Decisions](/decisions.md)
