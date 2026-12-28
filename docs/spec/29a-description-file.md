---
type: Spec
title: "ikarita spec 29a — the description file: descriptions outside the code"
description: "How a team keeps the description of each part in a file of docs/ikarita/descriptions/ in place of a comment in the code: the problem, the file and its entries, the hash of the code with no comments, the order of the sources, the quiet line of an old text, the kind of the file in the map folder, a folder that git ignores, and the move of an entry when a part moves. The first of three files. Built on 2026-12-23."
tags: [ikarita, spec, descriptions, description-file]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T15:58:59+09:00" }
---

This file is the first of three files on the description file. It says what the file is. The owner accepted the
design on 2026-12-23, and it is built. The rows D513 to D527, D547 to
D549, D590 to D596 and D985 are in [the decisions](/decisions.md).

| File | What it specifies |
| --- | --- |
| [29a](/spec/29a-description-file.md) | The problem, the file, the entries, the hash of the code, the sources, old text, the map folder, moves and removals |
| [29b](/spec/29b-description-file-command.md) | No choice, `ikarita describe`, the check, the hook and the agents, merges |
| [29c](/spec/29c-description-file-page.md) | Edit and Commit in the page, the local server, the size, the tests, the order of work, what is out of scope |

# The problem

Before `0.1.0-alpha.19` the description of a part was its doc comment in
the code (D52). The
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

**There is nothing to choose** (the owner, 2026-12-23; D590). Each
description that ikarita writes goes into the description file. A doc
comment that is already in the code still counts and still shows, but no
agent is told to write one (D591).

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
commit = "5e0c1f7d2b94a6e83c01d7f5a9b24e6c8d13f072"
code = "sha256:91c0d2e4b7aa1f03"

["module:shop-api::refunds"]
text = """
Refunds an order: checks the payment state, asks the payment service,
and writes the refund to the database."""
by = "claude-code/claude-opus-5-5"
at = 2026-12-23T11:40:00+09:00
commit = "1fd0b72c93ae45f6d8217b0e6a5c4f39d2e81b70"
code = "sha256:3f9a07c21be8d644"
```

| Key | Value |
| --- | --- |
| the table name | the stable name of the part (02d) |
| `text` | the description, Markdown, one line or more; the first sentence is the summary of the box (D52) |
| `by` | who wrote the text: `human:<name>` for a person, or `<tool>/<model>` for an agent (the form of OKF `generated.by`), or `unknown` (`--import`) |
| `at` | when the text was written: RFC 3339 with the offset of the clock of the writer, to the second |
| `commit` | the full hash of `HEAD` when the text was written (D592); no key before the first commit |
| `code` | the hash of the code of the part when the text was written ("The hash of the code") |

- **The text** follows the rules of a doc comment: the tool makes it
  uniform (`uniform` of `crates/core/src/describe.rs`: LF, no spaces at
  the end of a line, no empty line at the start or the end), and it must
  have a first sentence (`first_sentence`). At most 2 000 bytes, and no
  control character but a tab and a line end.
- **`by` and privacy.** `human:<name>` takes `user.name` of git. The same
  name is already in each commit of that person, so the file adds no new
  fact. The tool never writes an e-mail address.
- **`commit` helps the reader, `code` decides.** `commit` says which
  version of the repository the writer had. When the working folder had
  changes that no commit had, the text can describe those changes: they
  are in the next commit, not in `commit`. So the test for old text is
  `code`, never `commit` (D592). After a squash or a rebase, the commit
  can be gone from the host of git; the text and `code` stay right.
- **The name of a person stays inside git** (D596). In a map that leaves
  the computer (`ikarita share`, the button `Share`, `ikarita open
  --out`), `by` is `a person`, and the name is not in the data. A tool
  with its model stays, because it says how much to trust the text. The
  map of `ikarita open` and the committed pages show the name.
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
3. in each entry: `text`, `by`, `at`, `commit`, `code`, then the unknown keys;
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
| `code <sha256 of the code>` | for each path in `files` of the part (02b) whose comments the reader finds; the lines of the files in byte order |
| `file <sha256 of the bytes>` | for each other file |
| `code <…>`, or `lines <sha256 of the lines>` | when the part has a `span` (a module written inside a file, D118): the same, for its lines only |
| `part <stable name>` | for each part directly inside it, in byte order |
| `fact <name> <value>` | for each fact of the part, in the order of 02a |

- Before a hash, each CR LF and each CR in the bytes becomes LF, so a
  clone on Windows gives the same hash. A file with a NUL byte keeps its
  bytes, and a Git LFS file has its oid, so each clone has one hash (D549).
- **The place does not count** (D549): no path and no line number. A file
  that only gets a new name, or a module that only moves down in its file,
  is the same code.
- **So:** a file part changes its hash at each change of the code of its
  file. An App or a crate changes its hash when its own files change (its
  `Cargo.toml`, `package.json`, root file) or when a part comes inside it
  or goes; not at each change of a file of a part inside it. A data store
  changes its hash when its facts change. A content folder (28a) changes
  its hash when one of its files changes.
- The hash comes from the files of the tree that the command reads (the
  working folder, the index in the hook, the commit in CI), so the
  committed map depends only on the commit (D69).

### Comments do not count

(D595) A team runs `ikarita describe --import`, then deletes its old
comments. The code did not change, so no card must say that it did.

**The code of a file** is its text with these changes, in this order:

1. each comment goes. When a space or a tab is on both sides of it, the
   one after it goes too, so `a /* b */ c` and `a c` are one code;
2. the spaces and tabs at the end of each line go;
3. each empty line goes, and the last line ends with a LF.

So a deleted header with the empty lines around it gives the same hash.
The spaces at the start of a line and between two words count, so a run
of a formatter is a change of the code. The steps 2 and 3 do not touch a
token on more than one line (a string, a template, a heredoc, the text of
JSX): each byte of it counts.

**A comment inside a string or a template is text**, because the parse of
the reader finds the comments, not a search in the text. The reader runs
in its parse child (03e), one file in each request, so a file that stops the parse costs only that
file.

| Files | How the comments are found | These comments stay code, because a tool of the language reads them |
| --- | --- | --- |
| Rust (`.rs`) | the tokens of `proc-macro2`: all between two tokens is a space or a comment; `///`, `//!`, `/** */` and `/*! */` go too | `#[doc = "…"]` is an attribute, so it stays. A `///` that a macro reads (the help of a command line made by a derive) goes, as each doc comment |
| TOML (`Cargo.toml`, `wrangler.toml`) | the tree of `toml_edit` | none |
| Go (`.go`) | the tree of tree-sitter | `//go:…`, `// +build`, `//export`, `//line`; and each comment of a file with `import "C"`, where a comment is C code |
| JavaScript and TypeScript, with JSX | the tree of tree-sitter | `@ts-nocheck`, `@ts-check`, `@ts-ignore`, `@ts-expect-error`, `@jsx…`, `@flow`, `/// <reference …>`, `@vite-ignore`, `webpack…`, `turbopack…`, `__PURE__`, `__NO_SIDE_EFFECTS__`, `sourceMappingURL` |
| `.vue`, `.svelte`, `.astro` | the same tree, for the script blocks; and the HTML comment that is the first thing in the file (D382) | as above; each other byte of the markup and the style counts, also a comment |
| Ruby (`.rb`, `.rake`, `.ru`, `.gemspec`, `Gemfile`, `Rakefile`) | the tree of tree-sitter; `=begin … =end` goes too | `#!`, `frozen_string_literal:`, `encoding:`, `warn_indent:`, `shareable_constant_value:`, `typed:` (Sorbet) |
| PHP (`.php`; not a Blade file) | the tree of tree-sitter ([31b](/spec/31b-php-inside.md)) | an annotation of Doctrine or Symfony (`@ORM\Column`), the header `Plugin Name:`, `Theme Name:` or `Template Name:` of WordPress (D598) |
| Python (`.py`, `.pyw`) | the tree of tree-sitter; the docstrings go too, except in a file that uses `__doc__` ([32b](/spec/32b-python-inside.md), D619) | `#!`, the coding line, `# type:`, `# pyright:`, `# mypy:`, `# cython:`, the block `# /// script` |
| A notebook (`.ipynb`) | the scanner of the Python reader: only the code of the code cells counts, with the rule of Python for each cell ([32g](/spec/32g-python-jobs-addresses.md), D707) | as Python |
| `.jsonc`, `wrangler.json` | the scanner of the JSONC reader, after a parse with no error | none |

**These keep the hash of their bytes** (`file`), so each change counts:

- a file that does not parse, that is not UTF-8, that starts with a byte
  order mark, that is larger than 4 MiB, or that has more tokens than the
  limit of its reader (03e);
- `go.mod`, where `// indirect` has a meaning;
- the other kinds of files: JSON, YAML, CSS, HTML, SQL, ERB, Markdown.

A file that parses at one commit and not at the next changes its hash;
that is a change of the code.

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

> Written by claude-code/claude-haiku-4-5 on 2026-03-01, for commit 1fd0b72. The code changed after this text.

When the hash is the same, the line is `Written by <by> on <date>, for
commit <short hash>.`, also quiet. A reader sees a person as the name with no
`human:` (`Written by Ada`), or as `a person` when the entry has no name;
the file and the JSON keep `human:<name>`. The date is the date of `at`, as
written. The commit has 7 digits; it is a link when the links of the page
to the code are links (12e), and an entry with no `commit` has no such
words.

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
- `docs/ikarita/.gitattributes` (09a) does not change, and no rule of
  `docs/ikarita/.gitignore` names this folder (D1108).

# A folder that git ignores

(D593) A person can use ikarita alone, in a team that does not want its
texts. Then `docs/ikarita/descriptions/` is in `.gitignore`, and the
texts are only on that computer. "Ignored" is the answer of git for the
path of the description file: a rule for the folder or for one file, in
any `.gitignore`. A file that git tracks counts as tracked, also under a
rule.

| Where | What happens |
| --- | --- |
| `ikarita open`, `ikarita share` | show the texts |
| the committed pages | never hold them, so each clone makes the same bytes and `check` stays current |
| the hook, `map` and `check` | ask for no text of a part whose file is ignored |
| the hook | never adds the file to a commit |
| `ikarita describe` | writes the text and says that it stays on this computer |
| the card of a served page | has `Save`, no `Commit`, and one line that says why (29c) |
| moves | the entry follows its part to a new name, in the working folder |
| removals | an entry is never removed when its part goes, because git has no copy; no warning |

- **To start again with the team:** remove the rule and commit the
  folder. The texts are then in the pages at that commit.
- **To stop:** add the rule and run `git rm --cached` for the folder. The
  pages lose the texts at that commit; the file stays on the computer.
- A rule in `.git/info/exclude`, or in the global file of one person,
  works on that computer. CI does not know it, so CI can still name the
  parts. Use `.gitignore`.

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
     index and that no rename explains: the entry is removed, but not while
     ikarita cannot read a file ("A file that ikarita cannot read").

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

## A file that ikarita cannot read

(D985, I25) A part that is not on the map is not always gone. When a person
commits a `package.json` with a conflict mark of git, the map has no App for
it, and its parts come back when the file is repaired. Before
`0.1.0-alpha.38` the hook removed their texts at the first commit, so they
came back with no text.

**While ikarita cannot read one or more manifests of the tree, no entry goes,
from no folder.** The rule is wide on purpose. A service, a table or a
library is not in the folder of the file, and one root file can hide members
in other folders.

- **A manifest** says which parts there are: a `package.json`, a
  `tsconfig.json` or `jsconfig.json`, a `vercel.json`, a `composer.json`, a
  Python manifest, a `Gemfile`, a gemspec and a schedule file of Ruby. It
  cannot be read when its format is broken, also by a conflict mark of git.
  An empty manifest counts too, in each language, also when the language
  accepts it.
- **A broken `Cargo.toml`, `go.mod` or Wrangler file** is the same since
  `0.1.0-alpha.40` (D986, D1010, D1011). Before, it stopped the map.
- **A code file with a syntax error** hides parts too: a service that only
  this file calls, or the modules of a Rust file. The same rule holds when the
  map reads a code file only in part and did not at `HEAD`. A file that was
  already so at `HEAD` does not count, because some repositories hold one for
  ever, and their old entries must go. A changed file with conflict marks of git
  counts in the same way, because some parsers read it with no error.
- **A file that the person deletes, and an empty code file,** is a removal, as
  before.
- **A move:** the entry of a part whose code is still at its path stays at
  its name. It never goes to another part, also not to a new part at the same
  path. A rename of git moves the entry as before.
- **The commit of the repair of a manifest** also removes nothing, because
  `HEAD` cannot say which parts were gone and which ones were not read.
- **`map`, the hook and `check`** print one line for all these entries in
  place of `description-orphan`: `descriptions-kept`
  ([10d](/spec/10d-commands-output.md)). It names the file. With no such
  entry, the line is `manifest-unread`; the hook prints it only at the commit
  that changes the file, so a repository that holds a broken file for a test
  does not see it at each commit (D1012).
- **`describe --prune`** removes nothing while a manifest cannot be read, and
  gives the error `describe-prune-unread`. With only a code file that is read
  in part, it works as before. `describe <stable name> --remove` removes one
  text whose part is not on the map
  ([29b](/spec/29b-description-file-command.md)).
- **After the repair**, an entry of a part that is really gone has the
  warning `description-orphan`, as before.

The cost: a part that a person removes in the same commit as such a file
keeps its text until `describe --prune`.

# An update of the tool

(D760) A newer version can find more in a part: a folder that the code
serves becomes a part, and its files leave the App. Then the hash of the
App changes, and its code did not. Without a rule, the card would say "The
code changed after this text" until somebody writes the text again.

**When `ikarita map` or the hook writes over the map of an older version,
it gives an entry the hash of now when all of this is true:**

1. `HEAD` has a map of an older version, and the same entry (each key).
2. The page of the part at `HEAD` has the quiet line of this entry with no
   "The code changed after this text". The older version compared the hash
   by its own rules, so this page is its proof that the text was current.
3. This version gives the part the same hash for the tree of `HEAD` and for
   the tree that the command reads. So its code did not change after `HEAD`,
   also not by a file that goes. The rules of "The hash of the code" decide:
   a change of only comments, or of a file that is now in a part inside, is
   no change of this part.

- **Only `code` changes.** `text`, `by`, `at` and `commit` stay. One line says
  it (`descriptions-renewed`, 10d).
- **In all other cases the entry stays**, and the line shows as before: no
  commit yet, no map at `HEAD`, no page of the part, a text that is not
  committed, a text that was old already, or a tree of `HEAD` that gives no
  map. The same version does nothing. A build from source does nothing,
  because it does not raise the version of a map (11c).
- **A merge** compares with `HEAD`, the branch that takes the other one. A
  part that the merge changes keeps its line. After **one cherry-pick or one
  revert**, the hook compares with the parent of the new commit (11a).
- **A folder that git ignores:** no page of the commit has these texts, so
  there is no proof, and the entry stays.
- **An entry that comes later from a branch of the older version** stays too:
  the map of `HEAD` is then not older. Write its text again.
- **`check` never does it.** The new hash is in the description file of the
  commit, so `check` needs no history and gives the same answer in a clone
  with one commit.

**The limit: a map that was not current at `HEAD`.** A rebase, a pick of
several commits, a merge on GitHub or `git commit --no-verify` can change code
with no new map. When the first map after it comes from a newer version, the
page at `HEAD` still says that the text is current, and the rule hides that
change. It hides only the quiet line, only for the parts whose hash the newer
version changes, and only when nobody repaired the map: `ikarita check` in CI
already failed on that commit. The tool cannot see it from `HEAD`, because it
cannot make the map of the older version. To be sure, run `ikarita map` with
the older version before the update.

# Related

- [29a — the description file](/spec/29a-description-file.md)
- [29b — the command and the check](/spec/29b-description-file-command.md)
- [29c — the page, the size, the tests and the decisions](/spec/29c-description-file-page.md)
- [23a — description templates](/spec/23a-description-templates.md)
- [23b — the local server](/spec/23b-local-server.md)
- [09a — the committed map](/spec/09a-committed-map.md)
- [Decisions](/decisions.md)
