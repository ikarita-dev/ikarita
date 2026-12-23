---
type: Spec
title: "ikarita spec 29c — the description file: Edit and Commit in the page, the size, the tests and the decisions"
description: "How a person edits a description in the card of ikarita open and commits it: the button Edit, the text field, Save through the local server with a check that the file did not change, the button Commit that commits only the description file, the cases where git refuses; the size of the page, the tests, the order of work, and what is out of scope. The third of three files. Built on 2026-12-23."
tags: [ikarita, spec, descriptions, description-file]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T22:09:37+09:00" }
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
- **The limits** of 23b rule 4: the body of `POST /description` is at most 16 KiB: 2 000 bytes of text can be longer in JSON.

## Commit

A click on `Commit` sends `POST /commit` with `{ "part": "<stable
name>" }`. The server finds the description file of the part, and runs:

```
git commit --only -m "docs: describe <label>" -- <description file>
```

- **Only that file.** `--only` with a path commits that path and leaves
  each other staged file staged and out of the commit. The hook
  `pre-commit` of ikarita runs as for each commit: it writes the map
  pages that the new text changes and adds them. So the commit holds the
  description file and those pages. When the tool is newer than the
  committed map, the hook also raises the version, as at each commit.
- **The evidence** (step 1 of the work, git 2.31.8 and git 2.54): git gives
  the hook a temporary index, and the pages are in the commit. The real
  index does not get them, so `post-commit` repairs it (11a). That repair
  stopped when another file in `docs/ikarita/` was staged. It now goes path
  by path (D547): the pages are clean after the commit, and each other
  staged file stays staged.
- **A new file.** `--only` refuses a file that git does not know, so the
  server runs `git add --intent-to-add` first, and removes the file from
  the index again when git makes no commit.
- **With no hook of ikarita**, the commit holds only the description file.
  When the hook says that it did not update the map, the page says it too.
- **The answer** names the commit: `✓ Committed as 4f0c2a1: docs: describe refunds.`
- **Before git runs**, the server refuses with 409 and one sentence:

| Case | Words |
| --- | --- |
| A merge, a rebase, a cherry-pick or a revert is in progress | `A merge is in progress. Commit the description file with the merge.` (the name of the operation in place of "merge") |
| The file is the same as in `HEAD` | `Nothing to commit: the description file is the same as in the last commit.` |
| The file has conflict markers or does not parse | `The description file has a merge conflict or an error. Repair it, then reload the page.` |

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
- `GET /` makes the page again when a description file changed on the disk,
  with the same map of the code and the same compared point. So a reload
  shows the text of an agent or of a Save.
- One Save or Commit runs at a time.

# The size

Measured in bytes, with no minification:

| Files | Before | After | Limit |
| --- | --- | --- | --- |
| `local` | 176 526 | 177 528 | 180 000 |
| `file` | 164 401 | 165 403 | 180 000 |
| `/template.js` and `/template.css` | 17 418 | 18 736 | 24 000 |
| `/edit.js` and `/edit.css` | none | 8 042 | 24 000 |

- The template view and the edit part together passed 24 000 bytes, so the
  edit part is a pair of its own, `/edit.js` and `/edit.css`, with the rules
  of D391: public, only the Host check, loaded with the served page.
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

# Decisions

The rows D513 to D527 are in [the decisions](/decisions.md), each with its
mark: what the owner confirmed and what the lead proposed. The rows D547 to
D549 come from the build; the owner has not confirmed them.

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
