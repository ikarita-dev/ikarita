---
type: Spec
title: "ikarita v0 spec — the content of a part"
description: "Specifies the entry points and pages, the descriptions and the first sentence, the relation \"uses\", what the map did not look for, and the files of a part."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T18:34:46+09:00" }
---

This file is the second of five files on the model of ikarita v0. It
specifies what a part holds besides its name and kind: the entry points
and pages, the description, the relation "uses", what the map did not look
for, and the files of each part. The words "part", "kind", "stable name"
and "place" have the meaning of [The parts](/spec/02a-parts.md).

This file does not specify how a reader finds each fact (see the reader
files), how the core shows a relation on the containing parts (see
[The core: the levels](/spec/07b-core-levels.md)) or decides that a part
changed (see [The core: the change](/spec/07c-core-change.md)), or the
JSON form (see [The map data](/spec/02c-map-data.md)).

# Entry points and pages

An entry point is one place where a request from outside enters a part
(D33). A page is a template that a part shows. Neither is a part: each is an
item in a list on the part that owns it. The owner is the deepest part
that contains the code of the item. So a module written inside a file can
own an item, and the crate owns an item in the root file of a target.

## Interface types

| Machine value | Word in the views | Label | Example |
| --- | --- | --- | --- |
| `rest` | REST | `<METHOD> <path>` | `GET /products`, `POST /orders/{id}/refund` |
| `mcp` | MCP | `tool <name>` | `tool find_product` |
| `utcp` | UTCP | (no pattern in v0) | none |
| `cli` | CLI | `<program>` and each subcommand, with one space | `shop import` |
| `worker` | Worker (D111) | the name of the handler: `fetch`, `scheduled` or `queue` | `fetch` |
| `desktop` | Desktop (D111) | `command <name>`, for a command that the window of a desktop app calls | `command set_price` |

- REST: `METHOD` is the HTTP method in capitals when the pattern knows
  the method as a word (for example the Axum method `get`, the chi method
  `Post`). In a pattern string of `net/http` (Go 1.22, for example
  `"GET /products"`), the method is as written, because `net/http`
  compares the method with its case. A route that answers each method has
  `ANY`. The path is as the code writes it, with the prefix of each
  literal nesting joined in front. A route with two methods is two entry
  points.
- CLI: one entry point for each command that a person can run. The label
  has the name of the program and the path of subcommands. It has no
  arguments and no options.
- UTCP has no pattern in v0, so no entry point has the type `utcp` (D106).
  The value is kept for later. The label form is set with the first
  pattern.

## The fields

```text
EntryPoint { interface, label, pattern, place }
Page       { label, pattern, place }
```

- `page` of an entry point is the label of the page that a route shows, for
  example `Orders/view.php` ([33a](/spec/33a-request-map.md), D770). The key
  is there only when the reader knows it.

- `interface` is the machine value of the interface type. The word is
  only in the views.
- `pattern` is the identifier of the pattern that found the item (D79).
  The identifiers of v0 are in [The patterns](/spec/03c-patterns.md).
- The label of a page is the path of the template as the code writes it,
  for example `pages/orders.html`. From `0.1.0-alpha.8`, the label of a
  page of a framework is its route path, for example `/blog/[slug]`, and
  its place gives the file ([22c](/spec/22c-website-api-pages.md), D313).
- `place` is the line of the item in the code (D28).
- Order of entry points: by interface type in the order of the table above,
  then by label in byte order, then by place. Order of pages: by label,
  then by place. Two items with the same fields are one item.

# Descriptions

The description of a part is its doc comment in the code (D52). No text
from a language model goes into the map data (D54).

```text
Description { summary, docComment: Text | null, manifestDescription: Text | null }
Text        { text, place, lastLine }
```

| Kind | `docComment` | `manifestDescription` |
| --- | --- | --- |
| module | the inner doc comment (`//!`) at the top of its file, or inside its braces for a module written inside a file; when it has none, the outer doc comment (`///`) on its `mod` item | null |
| crate | the doc comment at the top of the root file of its main target | the `description` in `Cargo.toml` |
| Go package | the package doc comment | null |
| Go module | the package doc comment of its root package; null when it has no root package (D112) | null |
| data store | null | null |

- The reader gives the text without the comment markers. The core then
  makes the text the same way for each reader: it changes each CR LF and
  each CR to LF, removes the spaces and tabs at the end of each line, and
  removes the empty lines at the start and at the end. An empty result is null.
- `summary` is the text on the box. It is the `manifestDescription` text when
  that is not null. Else it is the first sentence of the `docComment` text
  (D117). The card shows both texts (D117).
- `place` is the first line of the doc comment that gives text (not a
  directive, an empty line or a line with only `/*`), or the line of
  `description` in `Cargo.toml`. `lastLine` is the last line of the doc
  comment, or the last line of the value of `description` (the same line
  for a value on one line). The age of a description needs the whole
  range (see
  [The change view: the age of a description](/spec/13b-description-age.md)).
- The description is null when both texts are null. A null description
  shows as "no description yet" (D52).
- A part that is not code, for example a data store, always has a null
  description. Its facts describe it (D52).
- The number of parts without a description counts the code parts with a
  null description. The other parts are not in the count. The core shows the
  number as "N of M parts have no description", where M is the
  number of code parts (D52).

## The first sentence

The core cuts the first sentence from the text of a doc comment with these
steps:

1. Split the text into lines. A heading, a line that starts a code block
   and a list item can have spaces before their sign.
2. Skip the empty lines at the start. Skip each heading line (a line that
   starts with `#`) and the empty lines after it. If only headings remain,
   take the text of the first heading without its `#` signs and spaces, and
   stop.
3. Take the first paragraph: the lines up to the first empty line, the
   first line that starts a code block (```` ``` ```` or `~~~`), the first
   heading line, or the first list item (a line that starts with `- `,
   `* `, `+ ` or a number and `. `), whichever comes first. If the first
   line starts a code block, skip the block and continue from step 2.
   If the first line is a list item, the paragraph is the text of that
   item without its marker, with the lines after it up to the same ends.
   If no paragraph text remains, the docComment counts as null.
4. Trim each line and join the lines with one space.
5. Remove the targets of links: `[text](target)` becomes `text`,
   `[text][ref]` becomes `text`, `![alt](target)` becomes `alt`, `<url>`
   becomes `url` (only with no space and with a `:` or an `@` in it).
   Brackets and parentheses match by their depth, so `[![b](i.svg)](l)`
   becomes `b`. A link written as `` [`Name`] `` becomes `` `Name` ``.
   Other text, also code spans and emphasis signs, stays as it is.
6. Find the first end of a sentence. Read the characters from the start.
   Ignore each character inside a code span (between two backticks). A
   sentence ends at `.`, `!` or `?` when all of these are true:
   - the next character is a space or the end of the text (after any `)`,
     `"` or `'` that follows the sign);
   - the next character after the spaces is not a lowercase letter;
   - "the word before the sign" is the text between the last space before
     the sign (or the start of the text) and the sign, without a leading
     `(`, `"` or `'`;
   - for `.`: the word before it is not one letter, and it is not one of
     the abbreviations `e.g`, `i.e`, `etc`, `vs`, `cf`, `approx`, `incl`,
     `no`, `fig`, `mr`, `mrs`, `dr`, `st` (compared in lowercase).
7. The first sentence is the text up to and including that sign (and the
   closing `)`, `"` or `'`). When no end is found, it is the whole
   paragraph.
8. Trim the result. An empty first sentence (for example of `#` or
   `![](logo.svg)`) counts as no sentence: the docComment counts as null.

Examples:

| Doc comment | First sentence |
| --- | --- |
| `The public API. It checks the caller.` | `The public API.` |
| `Calls e.g. the supplier. Then stops.` | `Calls e.g. the supplier.` |
| ``Wraps `fs.read`. Then stops.`` | ``Wraps `fs.read`.`` |
| `# Shop API` / (empty) / `Answers each request.` | `Answers each request.` |
| (empty) / `Reads the [list](https://x.example/a.b). Then...` | `Reads the list.` |
| `Version 1.5 of the format` | `Version 1.5 of the format` |
| `#` | none: the docComment counts as null |
| `- Reads the file. Then.` / `- Writes.` | `Reads the file.` |

# The relation "uses"

v0 has one relation: A uses B (D45). It comes only from these facts:

| Fact (machine value) | In the code | From → to | Exact |
| --- | --- | --- | --- |
| `cargo-dependency` | a normal Cargo dependency on a crate of the repository | crate → crate | yes |
| `go-import` | a Go import of a package of the repository | Go package → Go package | yes |
| `package-dependency` | a dependency of a manifest on a package of the repository, for a later reader (D217) | app → app | yes |
| `import` | an import that names a part of the repository, for a later reader (D217) | code part → code part | yes |
| `binding` | a binding name written as text in the code | code part → data store | yes |
| `served-folder` | a folder that a Wrangler file, or Go or Rust code, serves ([19d](/spec/19d-served-website.md), [28a](/spec/28a-content-and-static-folders.md)) | code part → app or folder | yes |
| `served-folder-above` | the same, when another website can also build the folder (D225) | code part → app | no |
| `package` | a package of the catalog that a manifest declares or the code imports, from `0.1.0-alpha.7` ([21a](/spec/21a-services-databases.md)) | code part → service or database | yes |
| `consumes` | a queue consumer of a Wrangler file, from `0.1.0-alpha.7` ([21c](/spec/21c-jobs.md)) | job → queue | yes |
| `runs` | a job runs the handler or the route of its code, from `0.1.0-alpha.7` ([21c](/spec/21c-jobs.md)) | job → code part | yes |
| `address` | an address of the code whose host is an own host, a host of the catalog or a web address, from `0.1.0-alpha.8` ([22a](/spec/22a-addresses.md)) | code part → code part, service or web address | no |
| `calls` | a call of a website to a path that a part serves, from `0.1.0-alpha.8` ([22c](/spec/22c-website-api-pages.md)) | code part → code part | no |
| `calls-route` | a call of a file to a route of its own app, whose whole path the code fixes ([33g](/spec/33g-request-map-nextjs.md)) | code part → code part | yes |
| `calls-action` | code of the browser, or a form, that calls a function of the server by its name (33g) | code part → code part | yes |
| `constant` | a constant name in Ruby code that names a class or module of another file, by the naming rule of Rails; its item of `found` has the name as the code writes it ([27c](/spec/27c-ruby-relations.md), D403). Also a name that PHP code gives in place of a class name: a function (`function format_price`), a plain path (`require lib/db.php`) ([31c](/spec/31c-php-relations.md), D568, D569). Also a name in a string that Django, SQLAlchemy or Celery resolves (`ForeignKey customers.Customer`), and an import that works only from the folder of its script ([32c](/spec/32c-python-relations.md), D623) | Ruby file → Ruby file, PHP file → PHP file, Python file → Python file | no |
| `class-name` | a class name in PHP code; the name rules of PHP and the autoload map of Composer give its one file; its item of `found` has the full name ([31c](/spec/31c-php-relations.md), D565) | PHP file → PHP file | yes |
| `reads-folder` | a call that reads a file or a folder by a fixed path; its item of `found` has the label of the folder as its name ([28a](/spec/28a-content-and-static-folders.md), D505) | code part → content folder or static folder | no |
| `runs-route` | a route names the code that answers it ([33a](/spec/33a-request-map.md)); its item of `found` has the method and the path | the way in → code part | yes |
| `shows-page` | the code shows a template | code part → folder of templates | yes |
| `includes-template` | a template includes a template of another folder, or uses it as its layout | folder of templates → folder of templates | yes |
| `loads-script` | a template loads a file of the static folder | folder of templates → static folder | yes |
| `uses-setting` | the code uses a constant or a setting of a file of the settings; the name of the setting finds the file | code part → folder of the settings | no |
| `sends-mail` | the code sends an e-mail with a template | code part → folder of templates | yes |
| `use-line` | a `use` line in Rust code | module or crate → module or crate | no |
| `path` | a path in Rust code, outside a `use` line | module or crate → module or crate | no |

- Cargo dependencies for tests and for build scripts do not count (D35).
- Not relations in v0: a call over the network, the SQL tables that a part
  reads or writes, a call through a trait (D45), and each fact that is not
  in the table.
- No relation in v0 comes from a language model (D48).

```text
Relation { from, to, exact, found: [Found] }
Found    { fact, place, name }
```

- The map data holds a relation between the two deepest parts that the fact
  names. For a Rust path, the deepest part is the last module of the path
  that is a part; a path that names an item stops at the module or crate
  that holds the item. The core shows the relation on the parts that
  contain them (D50); that rule is in
[The core: the levels](/spec/07b-core-levels.md).
- A reader gives facts, not relations: a `UsesFact` (see
  [The reader boundary](/spec/03a-reader-boundary.md)). For one `from`,
  one `to` (or one `toName`), one `fact` and one file, a reader gives one
  `UsesFact`: the one with the lowest line (a null line is lower than each
  number). The reader does not choose between an exact and an approximate
  fact.
- The core merges the facts into one relation for each pair (from, to).
  `found` lists each fact that gives the pair. `exact` is true when at
  least one fact in `found` is exact (D48).
- `name` is the binding name that the code writes, for the fact
  `binding` (for example `DB`), and the folder as the Wrangler file writes
  it for `served-folder` and `served-folder-above`; it is null for each
  other fact. The views write it: "binding `DB`", "serves `web/dist`".
- `found` has at most one item for each triple (fact, file, name): the
  place with the lowest line. The items are in this order: by fact in the
  order of the table above, then by path, then by line (null first), then
  by name (null first).
- The map data has no relation from a part to itself, to a part that
  contains it, or to a part inside it. A reader does not give such a fact,
  and the core drops one if it gets it.

# What the map did not look for

The map says what it did not look for (D46).

```text
NotLookedFor { text, place: Place | null }
```

- `text` is a short noun phrase that a view writes after the words "The
  map did not look for". It starts with a lowercase letter, except when
  it starts with a name, such as `SQL`, `UTCP`, `Rust` or `Axum`. It has
  no prefix for a language: the phrase names the language or the
  framework itself.
- `place` names the place in the code when the entry is about one place,
  else it is null. It can have a line.
- Entries with the same text and different places are separate entries. A
  view shows the text one time and lists the places.

The general entries of v0 are always present. No reader gives them:

| Text | Reason |
| --- | --- |
| `calls over the network` | D45; from `0.1.0-alpha.8` `calls over the network with no fixed address or path in the code` ([22a](/spec/22a-addresses.md)) |
| `UTCP entry points` | D106 |
| `entry points of frameworks with no pattern` | D106 |
| `external services and databases outside Cloudflare` | D33; from `0.1.0-alpha.7` replaced by `outside services and databases that no package of the catalog names` and `services that the code reaches by an address` ([21a](/spec/21a-services-databases.md)); from `0.1.0-alpha.8` the last one is `services that the code reaches by an address from configuration or a variable` ([22a](/spec/22a-addresses.md)) |
| `tests, examples, benchmarks and build scripts` | D35 |
| `a static folder that a configuration of the framework moves` | D509 |
| `pages that show a content folder through more than 6 steps, or with no line of the map` | D509 |

From `0.1.0-alpha.57`, `SQL tables`, `the difference between a read and a write` and `the path of a
request in an app of a framework other than …` (D45, D782, D889, D920) are no general entries any
more. The core adds only what is true for the apps of the repository, from
`crates/core/src/frameworks.rs` ([39b](/spec/39b-your-stack.md), D1130).

Each reader adds its own entries (see the reader files). The core adds
the entry `binding names with no data store in a Wrangler file`, with the
place of the binding name in the code, for each binding name that no data
store carries (see [The core](/spec/07a-core-map.md)). The entry for a
file that a reader cannot parse is the same for each reader: the text
`files with a syntax error`, and the place of the file, with a null line;
for a file that a limit of the reader refuses, the text is
`files too large or too deeply nested to read` (see [The reader boundary](/spec/03a-reader-boundary.md)).

Order: by text in byte order, then by place: a null place first, then by
path, then by line, with a null line first. Two equal entries are one
entry.

# The files of a part

`files` lists the files that belong to the part itself, not to the parts
inside it. The core uses them to see that a part changed between two
points in time (see [The core: the change](/spec/07c-core-change.md)).
Each file belongs to at most one part.

The core computes `files`. A reader gives only three facts for it (see
[The reader boundary](/spec/03a-reader-boundary.md)): `ownFiles` and
`folder` of each part, and `notOwned`. The core uses them in four steps:

1. **Never owned.** No part owns these files, so they never make a part
   "changed" (D126):
   - the files in `docs/ikarita/`;
   - the CI job file that the tool writes (see
     [Freshness: the CI job](/spec/11c-freshness-ci.md));
   - the files in `notOwned`: the files of tests, examples, benchmarks,
     build scripts and copies of published crates (D35; for the copies,
     see [The Rust reader](/spec/04a-rust-reader.md)), which each reader
     lists. A file that the reader of another language gives to a part
     stays in this part (D1185);
   - each file in a skipped path: a path with a folder of the list of
     skipped folders in [The reader boundary](/spec/03a-reader-boundary.md)
     (`testdata`, `node_modules`, `target`, `vendor`, or a name that
     starts with `.`) below the deepest declared folder that holds the
     file (below the root when none holds it). A declared folder is the
     `folder` of a part with `folderIsDeclared` (03a): the module folder
     of a Rust module. So a module folder with
     such a name is read normally (`src/target/` of the module `target`),
     and `src/routes/node_modules/x.js` is skipped;
   - each file whose name starts with `.`;
   - each markdown file (`.md`, `.mdx`, in any case), but in a content
     folder or a static folder it is content: the deepest such folder that
     holds it owns it (D507);
   - the lock files `Cargo.lock` and `go.sum`.
2. **Own files.** Each part claims its `ownFiles`:
   - a module in its own file: its files;
   - a crate: its `Cargo.toml` and the root file of each library and `bin`
     target;
   - a Go package: its built files and its files of other systems, not
     its test files (the words of [The Go reader](/spec/05a-go-reader.md));
   - a Go module: its `go.mod` only;
   - a module written inside a file, and a data store: no file.
   When two parts claim the same file, the part whose stable name is first
   in byte order owns it.
3. **Other files.** Each other file of the tree belongs to the part with the
   deepest `folder` that contains it. The folder of a crate, a Go module
   and a Go package is the folder of its `Cargo.toml`, `go.mod` or Go
   files. The folder of a module in its own file is its module folder: the
   folder where the files of its child modules are (`src/routes/` for the
   module `routes`). A module written inside a file and a data store have
   no folder. When two parts have the same folder, the order is: a part
   inside an app, an app, each other part; then by stable name in byte
   order. So it is: Go package, module, crate, Go module (D126).
4. A file in no folder of a part belongs to no part.

The list is sorted in byte order. A data store has an empty list; it
changes when its facts change. A module written inside a file has an empty
list; the core uses its `span` (see [The parts](/spec/02a-parts.md)) to see
that it changed (D118).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D28 | Entry points and pages |
| D33 | Entry points and pages; What the map did not look for |
| D35 | The relation "uses"; What the map did not look for; The files of a part |
| D45 | The relation "uses"; What the map did not look for |
| D46 | What the map did not look for |
| D48 | The relation "uses" (the core merges the facts) |
| D50 | The relation "uses" (named; the rule is in the core) |
| D52 | Descriptions |
| D54 | Descriptions |
| D79 | Entry points and pages (`pattern`) |
| D106 | Entry points and pages; What the map did not look for |
| D111 | Interface types |
| D112 | Descriptions |
| D117 | Descriptions |
| D118 | The files of a part |
| D126 | The files of a part |

# Related

- [The parts](/spec/02a-parts.md)
- [The map data](/spec/02c-map-data.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The patterns](/spec/03c-patterns.md)
- [The Go reader](/spec/05a-go-reader.md)
- [The core: the levels](/spec/07b-core-levels.md)
- [The core: the change](/spec/07c-core-change.md)
- [Freshness: the CI job](/spec/11c-freshness-ci.md)
- [The change view: the age of a description](/spec/13b-description-age.md)
