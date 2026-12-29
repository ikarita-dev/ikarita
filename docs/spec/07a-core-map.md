---
type: Spec
title: "ikarita v0 spec — the core: from the facts to the map data"
description: "Specifies how the core runs the readers and makes the map data from their facts: the run, the check, the join by a shared name, the merge of the relations, the descriptions, the files and their hashes, what the map did not look for, the final sort, and what the core adds around the map data."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T22:50:42+09:00" }
---

This file specifies how the core makes the map data from the facts of the
readers, in nine steps. The core is the part of the tool that is not a
reader (D76). The shapes of the facts are in
[The reader boundary](/spec/03a-reader-boundary.md). The shape of the map
data is in [The map data](/spec/02c-map-data.md).

This file does not specify the levels and the picture of each level (see
[The core: levels](/spec/07b-core-levels.md)), what "changed" means and the
marks of the change view and of the impact view (see
[The core: the change](/spec/07c-core-change.md)), or the places (see
[The places: boxes and rows](/spec/08a-places-rows.md)).

The core does the steps of the next nine sections in their order, for one
tree. Each step uses only the result of the steps before it.

# The run

1. The core makes the tree: the absolute root folder and the list of files,
   with the rules of
   [The reader boundary](/spec/03a-reader-boundary.md). Which tree a
   command reads (the working folder, the index, a commit) is in
   [Freshness: the hooks](/spec/11a-freshness-hooks.md) and
   [The change view: the compared point](/spec/13a-compared-point.md).
2. The core calls `recognises` of each reader, in reader order (`rust`,
   `go`, `wrangler`, `js`), with the list of files.
3. When no reader recognises a file, or when no reader that ran gives a
   part or an entry (a repository whose only `package.json` holds a
   linter, D236, or whose only `Gemfile` installs tools, 27a), the tool stops and writes no map (D59). The error is `NothingToMap`. It has no field.
   [The commands: output and messages](/spec/10d-commands-output.md) gives its message: it must say
   that the tool found no `Cargo.toml`, no `go.mod`, no Wrangler file and
   no TypeScript, JavaScript, Ruby, PHP or Python app outside the skipped folders, and
   that ikarita maps Rust, Go, TypeScript, JavaScript and Ruby (D460). In a hook, it is one line and the commit passes (D73).
4. The core calls `read` of each reader that recognises files. The readers
   run at the same time, each on its own thread, with the same tree and the
   same `CommandRunner`. The core waits until each of them has finished.
5. When one or more readers give a `ReaderError`, the tool stops and
   writes no map, also no part of a map (D59). It reports the error of the
   first reader in reader order that gave one.
6. Else the core has one `Facts` for each reader that ran.

The result does not depend on the order in which the readers finish,
because each next step sorts what it uses. A reader that did not run
gives no facts and no entries of `notLookedFor`.

# The check of the facts

Before the join, the core checks the facts of each reader with the list of
[The reader boundary](/spec/03a-reader-boundary.md) ("The core checks the
facts"). A failure is a defect of the reader. The tool stops with the
internal error of that list, and writes no map.

# The join by a shared name

A reader can give a relation to a part of a different reader. The core
joins the two by a name that they share (D78), with the rule of
[The core: the join by a shared name](/spec/07e-core-join.md). After the
join, each binding fact is zero, one or more facts with `to`, and the
entries of `notLookedFor` of the join are made.

# The merge of the relations

After the join, each `UsesFact` has `from`, `to`, `fact` and `place`.

1. **Drop.** The core drops each fact whose `to` is `from`, a part that
   contains `from`, or a part inside `from` (see
   [The content of a part](/spec/02b-part-content.md)).
2. **Group.** The core makes one `Relation` for each pair (`from`, `to`)
   that has at least one fact.
3. **found.** For each triple (`fact`, `place.path`, binding name) of the
   facts of the relation, `found` holds one item `{ fact, place, name }`:
   the place with the lowest line (a null line is lower than each
   number). `name` is the binding name for the fact `binding`, the
   folder as the Wrangler file writes it for `served-folder` and
   `served-folder-above`, else null.
   The items are sorted by fact in the order `cargo-dependency`,
   `go-import`, `package-dependency`, `import`, `binding`,
   `served-folder`, `served-folder-above`, `use-line`, `path`; then by path in byte order;
   then by line, null first; then by name, null first.
4. **exact.** `exact` is true when at least one item of `found` has the
   fact `cargo-dependency`, `go-import`, `package-dependency`, `import`,
   `binding` or `served-folder` (D48). Else it is
   false.
5. **Order.** The relations are sorted by `from`, then by `to`, in byte
   order.

# The descriptions

For each code part, the core makes `description` from `docComment` and
`manifestDescription` of its `PartFact`, with the rules of
[The content of a part](/spec/02b-part-content.md) ("Descriptions" and
"The first sentence"), in this order:

1. Make each text uniform (line ends, spaces at the end of a line, empty
   lines at the start and at the end). An empty text becomes null.
2. Cut the first sentence of the `docComment` text. When the cut finds no
   paragraph text, `docComment` becomes null.
3. When both texts are null, `description` is null.
4. Else `summary` is the `manifestDescription` text when it is not null, and
   else the first sentence of the `docComment` text (D117). The `place` of
   each `Text` stays as the reader gave it.

A part that is not code, for example a data store, always has
`description: null` (D52).

# The files of each part, and their hashes

## The files

The core computes `files` of each part from `ownFiles`, `folder` and
`notOwned`, with the rules of
[The content of a part](/spec/02b-part-content.md) ("The files of a
part"), in this order:

1. **Never owned.** Make the set of the files of the tree that no part
   owns. `notOwned` is the union of `notOwned` of all readers.
2. **Own files.** Visit the parts in byte order of stable name. For each
   part, and each path of its `ownFiles` that is not never owned and that
   no part has yet, the part owns the path. So when two parts claim one
   file, the part whose stable name is first in byte order owns it.
3. **Other files.** For each file of the tree that is not never owned and
   that no part owns after step 2: the candidates are the parts whose
   `folder` is at or above the folder of the file. The owner is the
   candidate with the deepest `folder`. When several have that folder,
   the order is: Go package, module, crate, Go module; then the first
   stable name in byte order.
4. A file with no candidate belongs to no part.
5. `files` of each part is the list of its paths in byte order.

## The hash of a file

The change view needs to see that the content of a part itself changed
(D34, D44). Only the change needs these hashes, so only the map of now for
the page and the map of the compared point have them. The maps of `map`,
`check` and the hooks, and the addresses of a commit (`36b`), have none
(D971). They still open each file of the parts: a file that cannot be
opened gives `read-failed` (`10d`). The core computes the hashes from the bytes of the files of the
tree that it read. It needs no git. The rule of "changed" that uses them is
in [The core: the change](/spec/07c-core-change.md).

**Lines.** The lines of a file are the pieces of its bytes after each LF:
each line holds its LF, and the last line can have no LF. A file that ends
with LF has no empty line after it. Line 1 is the first line. A CR is a
normal byte. These are the line numbers of a `span` (see
[The parts](/spec/02a-parts.md)).

**The hash of a file** in `files`:

1. Take the spans of all parts whose `span.path` is the path of the file.
2. Mark each line whose number n is in at least one span:
   `firstLine ≤ n ≤ lastLine`.
3. Join the bytes of the lines that are not marked, in their order.
4. The hash is the SHA-256 of these bytes, as 64 lowercase hexadecimal
   digits.

**A Git LFS pointer.** When the bytes of a file are a Git LFS pointer, the
hash of the file is the `oid` that the pointer names, not the SHA-256 of
the pointer. A file is a pointer when it has at most 1024 bytes, its
first line is `version https://git-lfs.github.com/spec/v1`, and it has a
line `oid sha256:<64 lowercase hexadecimal digits>` and a line
`size <digits>`. Reason: the export of an older commit gives the pointer
and not the content (it sets `GIT_LFS_SKIP_SMUDGE=1` and turns off each
filter, see
[The change view: the compared point](/spec/13a-compared-point.md)),
and the working folder has the content, whose SHA-256 is that `oid`. So
a file that did not change has the same hash in the two maps. A file
with a span is never a pointer, because a pointer has no Rust code.

So a change inside a module written inside a file does not change the
hash of the file that holds it. With no span, the hash is the SHA-256 of
all bytes of the file.

**The files that no reader reads** (pictures, fonts, sound, video, documents
and archives: the list of
[The change view: the compared point](/spec/13a-compared-point.md), D971).
In place of a hash of its bytes, such a file has the text `blob:<id>`, with
the id of its blob in git. Two files with the same blob have the same bytes,
so a picture that changed is changed, and the tool reads no picture.

- In a commit, the id is the one of the index of the export.
- In the working folder, the id is the one of the index of the worktree when
  git says that the file did not change after it (`git diff-files`, with each
  filter turned off). A file with the mark `assume-unchanged` or
  `skip-worktree` does not count as unchanged. Else the id comes from the
  bytes of the file (`git hash-object --no-filters`, which writes nothing).
- Git LFS: when the blob of the index is a pointer and the `oid` is the
  SHA-256 of the file, the file has the blob of the pointer.
- A commit that moves pictures into Git LFS changes their blobs: they show as
  changed, as in git.

**The hash of a span** of a module M written inside a file:

1. Take the lines `span.firstLine` to `span.lastLine` of `span.path`.
2. Mark each of these lines that is in the span of a different module
   whose span is inside the span of M (a module written inside M, at any
   depth).
3. Join the bytes of the lines that are not marked, in their order, and
   take the SHA-256, as above.

## The content of a part

The core keeps, beside the map data, one item for each part:

```text
PartContent { part: StableName, files: [FileHash], span: string | null }
FileHash    { path, sha256 }
```

- `sha256` is the hash of the file, or its `blob:<id>`.
- `files` has one item for each path of `files` of the part, in the same
  order. `span` is the hash of the span, or null when the part has no
  span. A data store has `files: []` and `span: null`; its facts are its
  content.
- The list is sorted by `part`. It is never in the map data and never in
  the committed map. The core keeps it with the map data of a commit in
  its cache (see
  [The change view: the compared point](/spec/13a-compared-point.md)).

# What the map did not look for

`notLookedFor` of the map data holds, as one list:

1. the general entries of
   [The content of a part](/spec/02b-part-content.md); they are always
   present, also when a reader did not run;
2. the entries of each reader that ran;
3. the entries of the core: the ones of the join (`binding
   names with no data store in a Wrangler file`), the submodules, and the Go and the Rust files with no manifest in a
   folder above them ([39d](/spec/39d-nothing-silent.md), D1135).

The list is sorted by text in byte order, then by place: a null place
first, then by path, then by line, with a null line first. Two equal
entries (the same text and the same place) are one entry (D46).

# The map data

The core makes the map data of [The map data](/spec/02c-map-data.md):

1. `parts`: one `Part` for each `PartFact`, with the fields of the model,
   without `ownFiles`, `folder` and `sharedNames`. `description` and
   `files` come from the sections above. `relations` and `notLookedFor`
   also come from the sections above.
2. Each list in the order that the model gives: `parts` by `name`,
   `relations` by `from` then `to`, and each list inside a part in the
   order of its section. The JSON text has the exact form of the model.

The same tree gives the same bytes, on each computer and at each run
(D69). The core uses no order of a hash table or of the file system, no
time and no random number. The order in which the readers finish does
not count.

**The count of the parts with no description.** N is the number of code
parts whose `description` is null. M is the number of code parts. Data
stores are in neither number (D52). It is not a field of the map data: each
view computes it from the map data, and shows "N of M parts have no
description in the code". In `example-shop`: 5 of 29.

# What the core adds around the map data

The map data holds only facts of the code (D69). For the interactive page
and for a snapshot, the core adds these things around it. The committed map
never has them (D69).

| Thing | Where it comes from | File that owns it |
| --- | --- | --- |
| The name of the repository | The last name of the folder of the main worktree, from `git worktree list --porcelain` (the first `worktree` line), with a `.git` at its end removed. Never the name of a temporary folder of an exported tree. In a test of an example: the name of the example. | [The interactive page](/spec/12a-interactive-page.md) shows it; [Sharing](/spec/14a-sharing.md) and [The commands](/spec/10c-commands-open-skill.md) use this definition |
| The commit of `HEAD`, and whether the working folder has changes that are not committed | git; "changes that are not committed" has the one definition of [The change view: the compared point](/spec/13a-compared-point.md) | [The change view: the compared point](/spec/13a-compared-point.md), [Sharing](/spec/14a-sharing.md) |
| The compared point, its map data and the change data | the change rules | [The change view: the compared point](/spec/13a-compared-point.md), [The core: the change](/spec/07c-core-change.md) |
| The age of each description | git | [The change view: the age of a description](/spec/13b-description-age.md) |
| The levels, their lines and the neighbours of each part | the map data | [The core: levels](/spec/07b-core-levels.md) |
| The places of each level | the levels | [The places: boxes and rows](/spec/08a-places-rows.md) |
| The start position, the version of the tool, the date of a snapshot | the command | [The interactive page: the position](/spec/12f-page-position-keys.md), [Sharing](/spec/14a-sharing.md) |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D34, D44 | The files of each part, and their hashes |
| D46 | What the map did not look for |
| D48 | The merge of the relations |
| D52 | The descriptions; The map data (the count) |
| D59 | The run |
| D69 | The map data; What the core adds around the map data |
| D73 | The run |
| D76 | The introduction |
| D78 | The join by a shared name (the rule is in the join file) |
| D117 | The descriptions |

# Related

- [The parts](/spec/02a-parts.md)
- [The content of a part](/spec/02b-part-content.md)
- [The map data](/spec/02c-map-data.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The Rust reader: relations](/spec/04c-rust-relations.md)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The core: the change](/spec/07c-core-change.md)
- [The core: the join by a shared name](/spec/07e-core-join.md)
- [The commands: output and messages](/spec/10d-commands-output.md)
- [The change view: the compared point](/spec/13a-compared-point.md)
- [The change view: the age of a description](/spec/13b-description-age.md)
