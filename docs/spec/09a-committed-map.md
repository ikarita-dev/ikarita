---
type: Spec
title: "ikarita v0 spec — the committed map: folder, file names and header"
description: "Specifies the folder docs/ikarita/, the files that the tool writes, overwrites and deletes there, the file name of the page of each part, and the header of each page."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T15:58:59+09:00" }
---

This file is the first of five files on the committed map: the markdown
pages that the tool writes in the folder `docs/ikarita/` of a repository.
GitHub shows them, and `ikarita check` compares them byte for byte. This
file specifies the folder, the safety rule, the file name of each page
and the header.

[The pictures](/spec/09b-committed-map-pictures.md) specifies the words of
a page, the Mermaid pictures, their limit, the list of the parts by row
and the byte rules. [The pages](/spec/09c-committed-map-pages.md)
specifies the links, the text from the code, the README page and the page
of a part. [The examples](/spec/09d-committed-map-examples.md) and
[the tests](/spec/09e-committed-map-tests.md) give complete pages and the
tests. When and how the commands write the
folder (the hook, the merge, `check`) is in
[Freshness: the hooks](/spec/11a-freshness-hooks.md) and
[The commands: map and check](/spec/10b-commands-map-check.md).

The committed map depends only on the code (D69). It has no date, no
commit, no name of the repository, no value of the computer and no
change view (D40). The only version in it is `x-ikarita-version` in the
README (D154).

# The folder

The folder boxes of the interactive page (D250) are not in the committed map: its pages and pictures keep level 1 with no folder ([The folder map](/spec/20a-folder-map.md), D251).

The map is in the folder `docs/ikarita/`, from the root of the repository
(D71). The tool owns this folder completely (D71). The folder holds only:

| File | Content |
| --- | --- |
| `README.md` | The first page: level 1 of the map (D101), `type: Map` |
| one page for each part | `type: Part`, also for a part with no parts inside (D110) |
| `.gitattributes` | The merge rule of the folder (below) |
| `.gitignore` | The rules that let git take each page (below) |

These are the **map files**. The tool computes all of them in memory
before it writes one. When a reader stops with an error, the tool writes
nothing (D59).

## The file .gitattributes

The bytes of `docs/ikarita/.gitattributes` are these three lines:

```text
# x-ikarita-format: "1"
# ikarita writes each file of this folder. Do not edit them by hand.
* text eol=lf merge=ikarita
```

- `merge=ikarita` names the merge driver that the setup puts in the local
  git configuration (see
  [Freshness: merges](/spec/11d-freshness-merges.md)) (D72). The pattern
  `*` gives it to each file of the folder, but the driver keeps the
  current version only of a map file (by its header, "Which files are
  files of ikarita" below); a foreign file gets the normal text merge, so
  a merge never loses a change to it (audit of M2, finding 5). With the
  driver, git reports no conflict in the map files, except in one case: one
  branch removed a part and the other branch changed the page of that
  part. The repair is `ikarita map` and then `git commit`; nobody edits
  the map by hand (D122,
  [Freshness: merges](/spec/11d-freshness-merges.md)).
- `text eol=lf` keeps the bytes with LF in each clone, so that `check`
  compares the same bytes on each computer (D69).
- The file does not set `linguist-generated`. A pull request on GitHub
  then shows the diff of the map, which is the change of the architecture
  (D66).

## The file .gitignore

(D1108) A page has the names of the folders of the code on its path, for
example `js-app/nextjs~2dfrontend/lib/utils~2ets.md`. The root `.gitignore` of
many repositories has a rule for a folder name: the usual one for Python has
`lib/`, `build/`, `dist/`, `env/` and `var/`. Then git ignored such a page, and
the `git add` of the hook failed, so no commit updated the map.

The bytes of `docs/ikarita/.gitignore`, for a map with crates and data stores:

```text
# x-ikarita-format: "1"
# ikarita writes each file of this folder. Do not edit them by hand.
# git keeps each page, also when another rule ignores a folder of the same name.
!/.gitattributes
!/.gitignore
!/README.md
!/crate/
!/crate/**/
!/crate/**/*.md
!/data-store/
!/data-store/**/
!/data-store/**/*.md
```

- There are three rules for each folder of the map, in byte order. A file in a
  deeper folder wins over the root `.gitignore`, over `.git/info/exclude` and
  over the global file of the person.
- **Not the one rule `!*`.** The rules name only what the tool writes. So a
  person can still ignore `docs/ikarita/descriptions/` (29a, D593), and a file
  such as `.DS_Store` that they ignore everywhere stays ignored.
- **A person who ignores the whole map folder** (`docs/`, `docs/ikarita/`,
  `docs/ikarita/*`) keeps that. No rule for a folder of the code ignores the
  path `docs/ikarita/.gitignore`. When git does not list the file and a rule
  ignores this path, the file is not a map file of that run, and the tool does not
  write it. The warning `map-folder-ignored` (10d) names the rule. When the file
  is already in a commit, the tracked pages stay tracked, git takes no new page,
  and the warning and the line of the hook name the rule.
- **A `.gitignore` that a person wrote in the folder** stays as it is: it is a
  foreign file, and the tool then has no `.gitignore` of its own.
- **The map of an older version** has no such file. The next `map`, or the hook
  of the next commit, writes it and takes the pages that were never in a commit.

## Which files are files of ikarita

A file in `docs/ikarita/` is a **file of ikarita** when each folder from
`docs/ikarita` down to it is a real folder (not a symbolic link) that
holds no `.git` (it is not another git repository), and:

- its name ends in `.md`, its first line is `---`, and one line before the
  next line `---` starts with `x-ikarita-format:`; or
- its name is `.gitattributes` or `.gitignore`, and its first line starts with
  `# x-ikarita-format:`.

One `\r` at the end of a line does not count, so a file of ikarita with
CR LF stays one (`check`: `different`). A regular file named
`.ikarita-*.tmp` (a run stopped) is a **temporary file**: `check` puts it
in `extra`, and `map` deletes it, also when git ignores it. Each other
file is a **foreign file**: the tool did not write it (D150). A symbolic
link is always a foreign file; the tool never follows it. A description
file in `descriptions/` is a third kind
([29a](/spec/29a-description-file.md)): `map` never deletes it, and it is
not foreign.

The tool looks only at the files of the tree that the command reads (also
for the version of the README): in the working folder, the tracked files
and the untracked files that git does not ignore; in the hook, the files
of the index (see [Freshness: the hooks](/spec/11a-freshness-hooks.md)).
In a test with no git, each regular file. So a file that git ignores (for
example `.DS_Store`) is never seen, except by the check 2 below.

## The safety rule

The tool never deletes or changes a file that a person wrote (D71). After
it computed the map files, `map` does these steps:

1. When `docs` or `docs/ikarita` exists and is a file or a symbolic link,
   stop with `map-folder-blocked` and its text for that path and kind
   (10d). Write nothing. The same when `docs` or `docs/ikarita` is
   **another git repository**: an entry named `.git` (a file, a folder or
   a symbolic link) is in it, or the index has a gitlink (mode `160000`,
   a submodule, also one that is not checked out) at its path. The map
   belongs to the repository that the command runs in; in another
   repository it could not be committed. The same, with the text for a
   folder inside the map folder, when a folder in or below
   `docs/ikarita/` holds `.git` (on the disk, also what git ignores) or
   is a gitlink of the index: the tool never writes, deletes or removes a
   folder in or below a folder that holds `.git`.

   **A gitlink in another letter case (D165).** The tool asks git for
   each gitlink at `docs` or below it in any ASCII letter case (`git
   ls-files -z --stage -- :(top,literal,icase)docs`, with no global
   pathspec magic of the environment), and compares each with `docs`,
   `docs/ikarita` and the folders inside it by the folder on the disk,
   not by the bytes of the path. A gitlink is at a path when it has the
   same bytes, or when it differs only in the letter case and its entry
   and the entry at the path are one entry on the disk (the same device
   and inode). When neither is on the disk (a submodule whose folder was
   deleted), it is at the path when the disk ignores the letter case:
   `.GIT` and `.git` of the root are one entry (with no `.git` at the
   root, the disk counts as one that keeps the case). A gitlink is
   inside the map folder when its first two pieces are at
   `docs/ikarita`. So on a disk that ignores the letter case (macOS by
   default) a submodule at `Docs`, checked out or not, blocks the map;
   on a disk that keeps it (Linux) `Docs` and `docs` are two folders,
   and a submodule at `Docs` does not block a map at `docs`. The message
   names the gitlink by its path in the index (`Docs`), which `git mv`
   moves; a gitlink comes before a `.git` on the disk.
2. For each map file, on the disk: when a foreign file, a symbolic link
   or a folder is at its path, or a file or a symbolic link where its path
   needs a folder, stop with an error that names that path. Write nothing.
3. Write each map file whose bytes are new or different; do not touch a
   map file whose bytes are equal. Write it to a temporary file in the
   same folder, `.ikarita-<16 random hexadecimal digits>.tmp`, then rename
   it to its path. It is not synced: a sync makes `map` on `example-fleet`
   about six times slower, and after a crash a new `map` repairs the map.
4. Delete each file of ikarita that is not a map file (the page of a part
   that no longer exists, or whose file name changed, D71), and each
   temporary file. Each write, rename and delete goes from the root through
   the handle of each folder on the way (`openat`) and follows no symbolic
   link, also when a folder becomes a link during the run (D1093). The
   description files, `AGENTS.md`, `CLAUDE.md` and the CI job files are
   written in the same way. After a failure, the tool deletes its temporary
   files and its new empty folders by their paths.
5. Leave each foreign file as it is; print one warning for each, with its
   path from the root.
   The read of the folder opens each file of the tree one time (D1106): the
   handle of a folder stays open for all the files in it, and the bytes that
   say what a file is are also the bytes that step 3 and `check` compare. A
   file on a link, in another git repository, over 64 000 bytes, or with
   other bytes than its page is looked at again by itself when the tool makes
   the plan. So the tool does not use an old look to replace a file.
6. Remove each empty folder inside `docs/ikarita/`, the deepest first; not
   `docs/ikarita/` itself. Never touch a file or a folder outside it.
   The walks of the folder (the temporary files, the empty folders) never
   follow a symbolic link and never enter a folder named `.git`, in any
   letter case.

When the hook runs `map`, it adds to the index only the paths of the map
files that step 3 wrote and of the files of ikarita that step 4 deleted:
never a foreign file, and never the whole folder. The repair of the
unmerged pages after a merge also adds only files of ikarita (see
[Freshness: merges](/spec/11d-freshness-merges.md)).

`check` writes nothing. It compares the map files with the folder and
reports each file in one of four groups. Each group makes `check` fail:

| Group | Meaning |
| --- | --- |
| `different` | a map file whose bytes in the folder are different |
| `missing` | a map file that is not in the folder |
| `extra` | a file of ikarita that is not a map file, or a temporary file |
| `foreign` | a foreign file |

A foreign file makes `check` fail because the tool owns the folder
completely (D71): the folder must be exactly the map of the code. The
repair is to move that file out of the folder; the message says so.
[The commands: map and check](/spec/10b-commands-map-check.md) and
[The commands: output and messages](/spec/10d-commands-output.md) give
the exact messages and the JSON form.

# The file of each part

Each part has one page (D110). Its path inside `docs/ikarita/` comes from
its stable name, its role, its label and its parent. The usual case stays
readable: `crate/shop-api/routes/orders.md`. Only what is needed is
escaped (D150).

## The encoding of a name

`E` changes one piece of text (a package name, a module name, a label) to
a piece of a path. The text is read as UTF-8 bytes, from left to right,
with a **case**, which is lower at the start:

1. An ASCII letter: when its case is not the current case, write `+` and
   change the current case. Then write the letter in lower case.
2. An ASCII digit or `_`: write it.
3. `-`: write it when it is not the first or the last byte of the text and
   the byte before it is not `-`. Else write `~2d`.
4. `.`: write it when it is not the first or the last byte of the text.
   Else write `~2e`.
5. Each other byte: write `~` and its value as two lowercase hexadecimal
   digits (`~20` for a space, `~2f` for `/`, `~40` for `@`, `~7e` for `~`,
   `~2b` for `+`, `~c3~a9` for `é`).

`F` changes the path of a folder to a piece of a path:

1. The folder `.` (the root of the repository) is `@root`.
2. Else apply `E` to the text, with these changes: each `/` is written as
   `-`, and each `-` and each `.` of the text is written as `~2d` and
   `~2e`, at each position.

So `F("tools/sync")` is `tools-sync`, and `F("tools-sync")` is
`tools~2dsync`.

## The path of each role

The path depends on the role (D218). The table gives the kinds of today, then
the kinds of a later reader.

| Part | Path |
| --- | --- |
| crate | `crate/` K `.md` |
| module | the folder of the page of its parent, `/`, [`@` E(target) `/`], E(label) `.md` |
| later part inside a part whose key is not a path (the Rust `binary`, D366, D369) | the folder of the page of its parent, `/`, kind `-` E(label) `.md`: `crate/tool/binary-tool.md`. A module name has no `-`, so `binary-plan.md` never meets the page `plan.md` of a module `plan`. The core takes the kind from the data and names no kind (D204) |
| Go module | `go-module/` F(folder) `.md` |
| Go package | the folder of the page of its Go module, `/`, F(label) `.md` |
| data store | `data-store/` kind `-` E(label) [`@` F(qualifier)] `.md` |
| later app | kind `/` F(key) `.md` |
| later part inside an app | the folder of the page of its parent, `/`, F(label) `.md` |
| outside service | `outside-service/` then as a data store; for the kinds `service` and `database` of the catalog, and `web-address` (the key is the site), the name is kind `-` E(key) ([21d](/spec/21d-services-view.md), [22d](/spec/22d-addresses-view.md)) |
| job | `job/` then as a data store |

- K is E(package name) for the crate key `<package name>`, and E(package
  name) `@` F(folder) for the key `<package name>@<folder>`. The package
  name has no `@`, so the key is cut at its first `@`.
- The **folder of a page** is its path without `.md`. So the modules of
  `crate/shop-api.md` are in `crate/shop-api/`.
- `[@ E(target) /]` is present only for a top module of a later target,
  whose stable name is `module:<crate key>~<target>::<name>`. The target
  is the text between `~` and the next `::`, after `module:` and the crate
  key of the parent. The modules inside it are in the folder of its page,
  so they need no target.
- The folder of a Go module is its stable name after `go-module:`. The
  label of a Go package is its short path, `.` for its root package.
- The key is the text of the stable name after the first `:`. When the key of a
  data store, an outside service or a job does not start with the label, the
  name is kind `-@` F(key). The kind of an app is never `data-store`,
  `outside-service` or `job`.
- kind is the machine value of the part (for a data store of today `d1`, `r2`, `kv`, `queue`,
  `durable-object`). The qualifier is the text of the stable name after
  `<kind>:<label>@`, when the stable name has more than `<kind>:<label>`.
  F is used for each qualifier, also for a `script_name`.

## Two more rules for each segment

A **segment** is one name between two `/` of the path, without `.md`.

1. **Reserved names.** When a segment is `con`, `prn`, `aux`, `nul`,
   `com0` to `com9`, `lpt0` to `lpt9`, `index` or `log`, its first letter
   is written as `~` and two hexadecimal digits (`con` → `~63on`, `index`
   → `~69ndex`). Windows refuses the first names (D108; a map can be
   cloned there). OKF reserves `index.md` and `log.md` at each level, and
   a map is often in an OKF bundle (`docs/`). `Index` is `+i+ndex`.
2. **Long names.** When a segment has more than 100 bytes, it becomes: its
   first 80 bytes, shortened so that it does not end inside an escape
   (`~` or `~` and one digit), then `~~`, then the first 16 lowercase
   hexadecimal digits of the SHA-256 of the whole segment. A file name
   then stays far below the limit of 255 bytes of each file system.

A segment is changed in the same way for the file and for the folder of a
page, so the pages inside a part stay in its folder.

## Why two parts never get the same path

1. Each path has only the characters `a`–`z`, `0`–`9`, `_`, `-`, `.`, `~`,
   `+`, `@` and `/`. It has no upper case letter and only ASCII. So a file
   system that ignores case, or that changes the form of Unicode text
   (macOS), sees two different paths as two different paths.
2. `E` can be read back: `~` and two digits is a byte, `+` changes the
   case, each other character is itself. A literal `~` or `+` is always
   escaped, so each path piece gives one text only. `F` is the same, with
   `-` read as `/`; `@` is never written by `E` or `F`, so `@root` is only
   the root folder.
3. The first folder (`crate`, `go-module`, `data-store`) names the family.
   Inside it, `/`, `@`, and the `-` after the fixed kind are at fixed
   places, and no piece contains `/` or `@`. So equal paths have equal
   pieces, and so equal stable names.
4. A reserved name reads back to the same text (`~69ndex` is `index`;
   `E` writes `~` only in an escape). Only a long segment has `~~`; two
   are equal only when their SHA-256 values start the same.
5. A file never has the path of a folder: a folder segment never ends with
   `.md`, because a crate key, a module name and the output of `F` have no
   `.`, and no module segment starts with `@`.

A module `README` gets `+readme.md` in the folder of its crate: allowed,
as the only README of the map is `docs/ikarita/README.md`.

## Examples

[The committed map: more examples and the tests](/spec/09e-committed-map-tests.md)
gives the path of each kind of stable name, also the escaped ones.

# The header

Each page starts with a small header in the Open Knowledge Format (D101).
It has no date (D69). The title and the words are those of
[The pictures](/spec/09b-committed-map-pictures.md). The keys, in this
order:

| Key | README | Page of a part |
| --- | --- | --- |
| `type` | `Map` | `Part` |
| `title` | `"Map of this repository"` | the title of the part, for example `"crate shop-api"` |
| `description` | `"The map of the architecture of this repository, made from its code by ikarita."` | the summary of the part (below) |
| `x-ikarita-format` | `"1"` | `"1"` |
| `x-ikarita-version` | the version of the tool, for example `"0.1.0"` | absent |

`x-ikarita-format` says that ikarita made the page and gives the version
of the format of the pages (D113). It goes up by 1 at each change of the
format of a page. `x-ikarita-version` and its rule (a map never goes back
to an older tool) are in
[Freshness: the CI job, the versions and the tests](/spec/11c-freshness-ci.md).

The README title has no name of the repository, because the map depends
only on the code (D69).

```text
---
type: Part
title: "crate shop-api"
description: "The public API of the shop."
x-ikarita-format: "1"
---
```

## The description in the header

- A code part with a description: its `summary` (D117).
- A code part with no description: `No description yet.` (D52).
- A part that is not code, for example a data store: its word with an upper case first letter, `: `, then
  each fact `binding` and then the fact of its resource name
  (`database-name`, `bucket-name`, `queue-name` or `class-name`), each as
  its word in lower case, one space and its value as a code span, joined
  with `, `, then `.`. Example:
  ``D1 database: binding `DB`, database name `shop-production`.``
  With no such fact: the kind word with an upper case first letter and
  `.` (`Queue.`).

This text is also the **summary** of the part in the lists of the pages.

## A YAML string

Each string value is in double quotes. Inside, these characters are
escaped, and no other:

- `\` as `\\`, and `"` as `\"`;
- U+0000 to U+001F, U+007F to U+009F, U+2028, U+2029, U+FEFF, U+FFFE and
  U+FFFF as `\u` and four upper case hexadecimal digits (a tab is
  `\u0009`).

So `:`, `#`, a backtick and each character outside ASCII stay as they are,
and each text gives valid YAML and one form of bytes. Example: the summary
``Reads `a:b` and "#x" \ y.`` gives
``description: "Reads `a:b` and \"#x\" \\ y."``.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D12 | The introduction (the markdown place) |
| D40 | The introduction (no change view) |
| D59 | The folder (nothing is written after an error) |
| D66 | The file .gitattributes |
| D69 | The introduction; The header |
| D71 | The folder; The safety rule |
| D72 | The file .gitattributes |
| D122 | The file .gitattributes (the one conflict) |
| D1108 | The file .gitignore |
| D101 | The folder; The header |
| D108 | Two more rules for each segment |
| D110 | The folder; The file of each part |
| D113 | The header |
| D117 | The description in the header |
| D150 | Which files are files of ikarita; The file of each part |
| D154 | The introduction |

# Related

- [The committed map: pictures](/spec/09b-committed-map-pictures.md)
- [The committed map: pages](/spec/09c-committed-map-pages.md)
- [The committed map: examples](/spec/09d-committed-map-examples.md)
- [The committed map: more examples and the tests](/spec/09e-committed-map-tests.md)
- [The stable names](/spec/02d-stable-names.md)
- [The parts](/spec/02a-parts.md)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
- [The commands: map and check](/spec/10b-commands-map-check.md)
- [The commands: output and messages](/spec/10d-commands-output.md)
- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: the CI job, the versions and the tests](/spec/11c-freshness-ci.md)
- [Freshness: merges](/spec/11d-freshness-merges.md)
