---
type: Spec
title: "ikarita spec 29a — the description file: descriptions outside the code"
description: "How a team keeps the description of each part in a file of docs/ikarita/descriptions/ in place of a comment in the code: the problem, the file and its entries, the hash of the code, the order of the sources, the quiet line of an old text, the kind of the file in the map folder, and the move of an entry when a part moves. The first of three files. Built on 2026-12-23."
tags: [ikarita, spec, descriptions, description-file]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T22:09:37+09:00" }
---

This file is the first of three files on the description file. It says what the file is. The owner accepted the
design on 2026-12-23, and it is built. The rows D513 to D527 and D547 to
D549 are in [the decisions](/decisions.md).

| File | What it specifies |
| --- | --- |
| [29a](/spec/29a-description-file.md) | The problem, the file, the entries, the hash of the code, the sources, old text, the map folder, moves and removals |
| [29b](/spec/29b-description-file-command.md) | The choice in the template view, `ikarita describe`, the check, the hook and the agents, merges |
| [29c](/spec/29c-description-file-page.md) | Edit and Commit in the page, the local server, the size, the tests, the order of work, what is out of scope |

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
  in this release; a description of a folder box comes later (confirmed
  by the owner on 2026-12-23).

## Why one file for each App

| Choice | Files | Merge conflicts |
| --- | --- | --- |
| One file for the repository | 1 | Many: each branch changes the same file |
| **One file for each App** | One for each App, plus `top.toml` | Few: the entries are sorted, with an empty line between two entries (29b, "Two branches") |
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
  have a first sentence (`first_sentence`). At most 2 000 bytes, and no
  control character but a tab and a line end.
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
   `top.toml`: `this repository with no App`; for an App in the root
   folder: `this repository`);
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
(29c, "The tests").

## The hash of the code

`code` says which code the text describes. The tool computes it the same
way for each language. It builds a list of lines, in this order, and
`code` is `sha256:` with the first 16 hexadecimal digits of the SHA-256
of the list (64 bits are enough to see a change; it is not a safety
check):

| Line | When |
| --- | --- |
| `file <sha256 of the bytes>` | for each path in `files` of the part (02b); the hashes in byte order |
| `lines <sha256 of the lines>` | when the part has a `span` (a module written inside a file, D118) |
| `part <stable name>` | for each part directly inside it, in byte order |
| `fact <name> <value>` | for each fact of the part, in the order of 02a |

- Before a hash, each CR LF and each CR in the bytes becomes LF, so a
  clone on Windows gives the same hash. A file with a NUL byte keeps its
  bytes, and a Git LFS file has its oid, so each clone has one hash (D549).
- **The place does not count** (D549): no path and no line number. A file
  that only gets a new name, or a module that only moves down in its file,
  is the same code.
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
  shows the text with no label, as today. A part with an entry and a doc
  comment shows both, each with its label, so the person sees an old
  comment and can remove it (confirmed by the owner on 2026-12-23).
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
- `docs/ikarita/.gitattributes` (09a) does not change.

# Moves and removals

A stable name comes from the path of the part or from its name in the
code (02d). When a file moves or gets a new name, the part can get a new
stable name, and its entry must follow it.

- **The hook `pre-commit`** compares the index with `HEAD`, with the
  renames of git (`git diff --cached --name-status -M HEAD`):
  1. for each part of `HEAD` with an entry whose file the index renames,
     and a part of the index at the new path with the same kind: the
     entry goes to the new stable name, with its `text`, `by`, `at` and
     `code` as they are;
  2. the same for a part whose file keeps its path and whose name changed
     (an App with a new name in its manifest), when exactly one new part
     fits (D549);
  3. for each part of `HEAD` with an entry that is not on the map of the
     index and that no rename explains: the entry is removed.

  An entry of a name that `HEAD` never had, or with two possible new
  parts, stays, with the warning `description-orphan`.

  The hook writes the description files that change and adds them to the
  index with the map files (11a). It never adds another file.
- **`ikarita map`** in the working folder does the same between `HEAD`
  and the working folder.
- **`ikarita check`** in CI never writes. An entry whose stable name is
  not a part is the warning `description-orphan` with the key and `Run:
  ikarita describe --prune` (exit as before: it never fails).
- So the committed pages depend only on the commit (D69): the moves are a
  write of an input file at the commit, as the hook writes the map.

# Related

- [29a — the description file](/spec/29a-description-file.md)
- [29b — the command and the check](/spec/29b-description-file-command.md)
- [29c — the page, the size, the tests and the decisions](/spec/29c-description-file-page.md)
- [23a — description templates](/spec/23a-description-templates.md)
- [23b — the local server](/spec/23b-local-server.md)
- [09a — the committed map](/spec/09a-committed-map.md)
- [Decisions](/decisions.md)
