---
type: Spec
title: "ikarita spec 29c — the description file: Edit and Commit in the page, the size, the tests and the decisions"
description: "How a person edits a description in the card of ikarita open and commits it: the button Edit, the text field, Save through the local server with a check that the file did not change, the button Commit that commits only the description file, the cases where git refuses; the size of the page, the tests, the order of work, the proposed decisions D513 to D527 and what is out of scope. The third of three files. A draft: the owner has not accepted it."
tags: [ikarita, spec, descriptions, description-file]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T15:30:00+09:00" }
---

This file is the third of three files on the description file.
[29a](/spec/29a-description-file.md) says what the file is, and
[29b](/spec/29b-description-file-command.md) how people and agents write
it. This file says how a person edits it in the page, and how the work is
done.

# Edit in the card

**Only a served page** (`ikarita open` in a terminal, 23b) has it. A
shared map, `open --out` and the page of `open` with no terminal have no
button and no text field (D392). The page must show the working folder:
a page of a point in the past has no button.

- **The button.** In the section "What it does" of the card (small and
  large): `Edit` when the part has a text; `Add a description` when it
  has none. It is a quiet button, after the text and the line "Written
  by" (29a, "Old text").
- **In each served page**, with each template and before a template
  (confirmed by the owner on 2026-12-23). The page can only write the
  description file (it never edits code), and the entry wins over a
  comment, so an edit works the same with each template. Before
  `template = "file"`, the words after Save add: `The description file
  now holds this text. To keep descriptions only there, choose
  Description file in the template view.`
- **The text field.** A click on the button puts a `<textarea>` in place
  of the text, with the text of the entry, or else the summary of the
  part (so an edit of a doc comment starts from its text). Under it:
  `Save` (primary) and `Cancel`. The field has 4 rows and grows with the
  text up to 12 rows. The keys: Ctrl+Enter or Cmd+Enter saves; Escape
  cancels when the text did not change.
- **The rules of the text** (29a) show under the field as the first rule
  that the text breaks: `Write at least one sentence.` or `Use at most
  2 000 bytes.` Save is off while a rule is broken.
- **No library.** The field is a plain `<textarea>`; no editor of rich
  text (out of scope).

## Save

The page sends `POST /description` to the local server with the key and
the origin of 23b:

```json
{ "part": "module:shop-api::refunds", "text": "Refunds an order: …", "base": "sha256:5d1e…" }
```

- **`base`** is the revision of the description file when the page
  loaded: `sha256:` and the first 16 hexadecimal digits of the SHA-256 of
  its bytes, or `none` when the file did not exist. The snapshot of the
  served page holds the revision of each description file.
- **The server** finds the file from the stable name (it never takes a
  path from the request, 23b rule 5), reads it, and:
  1. when its revision is not `base`, answers **409** with the current
     entry of the part. It writes nothing.
  2. else it writes the entry as `ikarita describe` does (29b): `by =
     "human:<user.name>"` (`human` when git has no name), `at` = now,
     `code` = the hash now; by a temporary file and a rename.
  3. answers 200 with the new revision of the file, the path of the file,
     and the description of the part as the map data has it (summary,
     texts, `by`, `at`, old or not).
- **The page** puts the new text in the card and the new summary in the
  box at once, from the answer, and keeps the new revision for the next
  Save. It sends one Save at a time; the button is off until the answer.
- **The words after Save**: `✓ Saved in docs/ikarita/descriptions/crate/shop-api.toml.`
  and the button `Commit`.
- **409**: `Someone changed this description file after the page loaded (for example an agent). Your text is not saved. Copy it, then reload the page.`
  The field keeps the text of the person; Save stays off until a reload.
- **The server stopped**: `The map server stopped. Run ikarita open again to save.`
  The field keeps the text (the words of D394).
- **The limits** of 23b rule 4: the body of `POST /description` is at
  most 4 KiB.

## Commit

A click on `Commit` sends `POST /commit` with `{ "part": "<stable
name>" }`. The server finds the description file of the part, and runs:

```
git commit --only -m "docs: describe <label>" -- <description file>
```

- **Only that file.** `--only` with a path commits that path and leaves
  each other staged file staged and out of the commit. The hook
  `pre-commit` of ikarita runs as for each commit: it writes the map
  pages that the new text changes and adds them, so the commit holds the
  description file and those pages. The worker checks this first (see
  "The order of work", step 1): after the commit, `git status` must show
  no change to the map pages, and each other staged file must stay
  staged.
- **The answer** names the commit: `✓ Committed as 4f0c2a1: docs: describe refunds.`
- **Before git runs**, the server refuses with 409 and one sentence:

| Case | Words |
| --- | --- |
| A merge, a rebase, a cherry-pick or a revert is in progress | `A merge is in progress. Commit the description file with the merge.` (the name of the operation in place of "merge") |
| The file is the same as in `HEAD` | `Nothing to commit: the description file is the same as in the last commit.` |
| The file has conflict markers or does not parse | `The description file has a merge conflict. Resolve it, then reload the page.` |

- **When git fails**, the server answers 500 with the first 5 lines of the
  standard error of git, and the page shows them under one sentence:

| Case | Words |
| --- | --- |
| git has no name or no e-mail | `git does not know who you are. Run git config user.name and git config user.email, then click Commit again.` |
| a hook stops the commit | `A git hook stopped the commit:` and the lines |
| each other failure | `git could not commit:` and the lines |

- **A detached `HEAD`** does not stop the commit. The answer adds `You are
  not on a branch.`
- The file stays saved in each case, and `Commit` stays, so the person
  can try again or commit by hand.
- The message of the commit is one argument of the process, never text
  of a shell. The label is the label of the part.
- The server runs git as the other commands do (`ikarita-git`, literal
  pathspecs).

# The local server

Two new routes, with the rules of 23b ("Safety"): the Host, the key in
`X-Ikarita-Key`, the origin of each `POST`, the limits, no path from the
request.

| Route | Answer |
| --- | --- |
| `POST /description` | writes one entry ("Save") |
| `POST /commit` | commits one description file ("Commit") |

- The snapshot of the served page gets, for each description file, its
  path and its revision; the data of the parts get the fields of 29a
  (texts with their source, `by`, `at`, old or not).
- `GET /top/<stable name>` (23b) does not change.

# The size

**Before the work**: `local` 174 054 bytes of 180 000 (D336); the folders
of 28a take about 600 bytes more, so about 5 350 bytes are free. The
template view (D391): 17 335 bytes of 24 000.

| What | Where | Estimate |
| --- | --- | --- |
| The labels of the sources for each part (the code of the crate card, used for each part), the line "Written by …", the words of "Old text" | each delivery (`local`, `file`, `shared`) | about 350 bytes |
| The button, the text field, Save, Cancel, Commit, the rules of the text, the words of the answers | the template view files, which only the local server sends (D391) | about 3 500 bytes of script and 500 of style |
| The choice `Description file` and its preview of an entry | the template view files | about 900 bytes |

- So `local` grows by about 350 bytes (to about 175 000 with 28a), and the
  template view grows by about 4 900 bytes (to about 22 200 of 24 000).
- **It fits, with little room.** When the template view passes 24 000
  bytes, the edit part goes to a third pair of files, `/edit.js` and
  `/edit.css`, with the rules of D391 (public, only the Host check, loaded
  with the page). The limit of 24 000 bytes stays for each pair.
- The worker measures each number after the first slice of the page.
- The data of `example-fleet` (D338) does not change: its map has no
  description file.

# The tests

- **Rust, the file**: read and write of each form of `text`, the written
  form, the fixed point (`write(read(x)) == x` for 20 files of the
  examples), an unknown key, a bad file (`descriptions-bad` with the
  line), the delete of an empty file, `top.toml`.
- **Rust, the hash**: each line kind of 29a (file, span, part inside,
  fact), CR LF and LF give the same hash, the hash in the working folder,
  the index and a commit.
- **Rust, the core**: the order of the sources, the labels, the line
  "Written by" with an old and a current hash, "description not updated"
  with an entry, a change of only a description file is not a change of
  a part.
- **The command `describe`**: a path and a stable name, `-` for standard
  input, each error code, `--by` in a terminal and with no terminal, the
  same text twice (no write), the same text with a new hash, `--remove`,
  `--stale`, `--import` (no code file changes), `--prune`, `--dry-run`,
  `--json`.
- **Freshness**: the hook moves an entry on a rename (`git mv`) and removes
  the entry of a removed part; `map` does the same in the working folder;
  `check` gives `description-orphan` and exits as before; the description
  file is not `foreign`; the hook adds only the map files and the
  description files that it wrote.
- **Two branches** (no merge driver, 29b): two branches that add
  different entries, not next to each other, merge with the normal merge
  of git and no conflict; the merge driver of 11d gives a description
  file the normal text merge.
- **The check and the agents**: the lines of the hook and CI after
  `template = "file"`, a part with only a doc comment counts as described,
  the block of `AGENTS.md`, the skill at most 100 lines.
- **The server**: `POST /description` and `POST /commit` with each rule of
  23b (Host, key, origin, size), an unknown stable name, the 409 of a
  changed file, two Saves in a row with the new revision.
- **The commit**: a real git repository with another staged file: the
  commit holds only the description file and the map pages, and the other
  file stays staged; no name in git; a merge in progress; a hook that
  fails; a detached `HEAD`; nothing to commit.
- **Browser, three engines**: Edit and Add, the rules of the text, Save,
  the card and the box after Save, 409, the server stopped, Commit and
  each refusal, Cancel and the keys, no button in a shared page and in
  `open --out`, the template view with four and with two choices, the
  preview of an entry; ink and paper; 1440, 1920 and 2560 px, and 390 px.
- **Size**: the tests of D336 and D391 with the new numbers.

# The order of work

1. **A test of git first**: `git commit --only` with the hook of ikarita
   in a repository with another staged file. If git does not give the
   result of "Commit", stop and report to the lead before more work.
2. The file: read, write, the hash, `top.toml`, the map folder kind, the
   order of the sources, "Old text" in the core and the pages.
3. `ikarita describe` and its options; `template file`; the check, the
   hook lines, `AGENTS.md`, the skill, the README of the map.
4. The moves in the hook and `map`, and `description-orphan`.
5. The page: the labels and the line "Written by"; then the template
   view (the choice and its preview); then Edit, Save and Commit; the
   server routes. Measure the size after each slice.
6. A test on scratchpad copies of real repositories (Rust only, and
   TypeScript with React), with pictures in ink, before the merge.

**The release** comes after release A of the content and static folders
(28a) and before their release B. Confirmed by the owner on 2026-12-23.

# Proposed decisions

These rows are proposed. They are not in [the decisions](/decisions.md)
until the owner accepts them. "Owner" marks what the owner decided on
2026-12-23; "lead" marks a proposal of the lead.

| Row | Decision | Changes |
| --- | --- | --- |
| D513 | A description can live outside the code, in one TOML file for each App in `docs/ikarita/descriptions/`, and `top.toml` for the parts with no App (owner: outside the code files, in `docs/ikarita/`; lead: one file for each App) | D52, D150 |
| D514 | An entry has `text`, `by`, `at` and `code`; the tool writes one form, and a write of a read gives the same bytes (lead) | |
| D515 | `code` is a hash of the own files, the span, the parts directly inside and the facts of the part, with LF line ends, 16 hexadecimal digits (lead) | |
| D516 | The summary comes from the entry first, then the order of D117; the card and the page label each text with its source, and a part with an entry and a doc comment shows both (lead; both texts confirmed by the owner on 2026-12-23) | D117, D147 |
| D517 | Nobody must check a description: the quiet line "Written by … The code changed after this text." takes the place of the age of D53 for an entry, and never fails a check (owner: no "not checked by a person", nobody is forced to check; lead: the words) | D53 |
| D518 | `template = "file"` and the choice `Description file` in the template view, for each language, as the first row, with no choice picked at the start; the title `Choose where descriptions go` (lead, after the owner's question on the screen with one choice; the first row and no pick confirmed by the owner on 2026-12-23) | D346, D352 |
| D519 | After `template = "file"`, a part with an entry or a doc comment counts as described; the hook and CI lines name `ikarita describe` (lead; the doc comment that counts confirmed by the owner on 2026-12-23) | D341, D354 |
| D520 | After `template = "file"`, `AGENTS.md` and the skill tell agents to run `ikarita describe` with `--by <tool/model>` and never to add description comments to code files (lead) | D58, D340, D344, D355 |
| D521 | The command `ikarita describe` with `--remove`, `--stale`, `--import`, `--prune`, `--dry-run` and `--json`; `--by` is required with no terminal (lead) | D57 |
| D522 | The hook and `map` move the entry of a part that git renames and remove the entry of a removed part; `check` only warns `description-orphan` (lead) | |
| D523 | **Later.** No merge driver for the description files in this release: the sorted entries with an empty line between them need the normal merge of git in most cases. A merge entry by entry in the driver comes later, if conflicts are a real problem (confirmed by the owner on 2026-12-23) | |
| D524 | A person edits a description in the card of a served page: `Edit` or `Add a description`, a plain `<textarea>`, `Save` through `POST /description` with the revision of the file, and a refusal when the file changed; in each served page, with each template (owner: edit in the map, a textarea, no editor of rich text, and Edit in each served page confirmed on 2026-12-23; lead: the flow) | D392 |
| D525 | `Commit` runs `git commit --only` of the one description file; the hook adds the map pages; a merge in progress, no change and a bad file are refused before git (owner: commit from the map; lead: the cases) | |
| D526 | The edit part is in the template view files; the deliveries get only the labels and the line "Written by"; a third pair of files when the template view passes 24 000 bytes (lead) | D391 |
| D527 | Two new words of the glossary: "Description file" and "Entry" (lead) | |

# Open questions

None. The owner answered the six questions on 2026-12-23: a doc comment
still counts in file mode, Edit is in each served page, `Description
file` is the first choice, the card shows both texts, a folder box gets a
description later, and this release comes after release A of 28a. The
owner also removed the merge driver from this release (D523).

# Out of scope

- An editor of rich text (formatting, lists, tables): the field is a
  plain `<textarea>`.
- Comments or threads on a description.
- A text that the tool writes by itself, with or without a language model
  (D54): an agent or a person writes each text, through a commit.
- A history of the entries in the page: git holds it.
- Edit in a shared page or in `open --out`.
- A description of a file that the map leaves out (tests, scripts).
- The removal of doc comments from the code: the team chooses it.
- A description of a folder box (D250): later.
- A merge driver that merges a description file entry by entry (D523):
  later, if conflicts are a real problem.

# Related

- [29a — the description file](/spec/29a-description-file.md)
- [29b — the command and the check](/spec/29b-description-file-command.md)
- [23a — description templates](/spec/23a-description-templates.md)
- [23b — the local server](/spec/23b-local-server.md)
- [Glossary](/glossary.md)
- [Decisions](/decisions.md)
