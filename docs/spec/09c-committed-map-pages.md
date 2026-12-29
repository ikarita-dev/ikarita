---
type: Spec
title: "ikarita v0 spec — the committed map: links, text from the code and the pages"
description: "Specifies the links, the text from the code in a page, and, line by line, the README page of docs/ikarita/ (level 1) and the page of each part: the path, the facts, what it does, the entry points and pages, Uses, Used by, Neighbours and Inside."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T22:52:58+09:00" }
---

This file is the third of five files on the committed map. It specifies
the links, how text from the code goes into a page, and each line of the
README page and of the page of a part, in order, with the fixed words.
The header and the file names are in
[The committed map](/spec/09a-committed-map.md). The words of a page are in
[The pictures](/spec/09b-committed-map-pictures.md). The
pictures, the limit, the list by row and the byte rules are in
[The pictures](/spec/09b-committed-map-pictures.md). Complete pages are in
[The examples](/spec/09d-committed-map-examples.md) and
[the tests](/spec/09e-committed-map-tests.md).

In the forms below, `<…>` is a value, and each other character is fixed.
Each block is followed by one empty line.

# Links

Each part and each relation links to its place in the code (D28). Each
link is relative to the page, so that it works on GitHub and in a local
preview of the repository.

- **To a page.** Let S be the folder of the page that has the link, and T
  the path of the target page, both from `docs/ikarita/`. Remove the
  folders at the start that S and T have in common. Write `../` for each
  folder that remains in S, then the rest of T. A page in the same folder
  is only its file name. Example: from `crate/shop-api/routes/orders.md`
  to `crate/shop-core.md` is `../../shop-core.md`; from `crate/shop-api.md`
  to `data-store/r2-shop-files.md` is `../data-store/r2-shop-files.md`.
- **To a file of the code.** Let d be the number of folders between
  `docs/ikarita/` and the page (0 for the README). Write `../` d + 2
  times, then the path of the file from the root of the repository. From
  `crate/shop-api.md` (d = 1): `../../../crates/shop-api/src/lib.rs`.
- **A line.** When the place has a line, add `#L` and the line:
  `../../../crates/shop-api/src/mcp.rs#L31`. GitHub opens the file at that
  line.
- **Escape.** In the target of a link, each byte of the path that is not
  an ASCII letter or digit, `-`, `.`, `_`, `~`, `/`, `+` or `@` is written
  as `%` and two upper case hexadecimal digits: a space is `%20`, `(` is
  `%28`, `#` is `%23`. So a target has no space and no parenthesis, and
  `#` only starts the line. The paths of the pages need no escape.
- The **text of a code link** is the place: `` `<path>:<line>` ``, or
  `` `<path>` `` when the line is null, as a code span (below).

# Text from the code

A page mixes fixed words with text from the code. Text from the code is
written in one of three ways:

1. **A name** (a stable name or a piece of it, a label, a path, a tag, an
   entry point label, the value of a fact) is a **code span**. GitHub
   then shows it as written: it does not read `*`, `_` or `[` in it, does
   not make an emoji of `::new::`, a link of `#12` or of an address, or a
   formula of `$x$`. The code span of a text t:
   1. Change each character U+0000 to U+001F and U+007F to U+FFFD.
   2. Let n be the length of the longest run of backticks in t. The fence
      is n + 1 backticks.
   3. When t starts or ends with a backtick or a space, and t is not only
      spaces, write one space after the opening fence and one before the
      closing fence (CommonMark removes them only then).
   4. An empty t is not a code span (CommonMark has none): write the word
      `(empty)`.
2. **A description** (a doc comment) is markdown, written as a quote (see
   "The quote of a doc comment" below).
3. **A summary** (the first sentence, or the `description` of
   `Cargo.toml`) is written as it is, on one line: each line break and
   each tab becomes one space, so that no page has a tab. It is markdown
   inline text.

A name in a Mermaid picture follows the rules of
[The pictures](/spec/09b-committed-map-pictures.md).

# The README page

`README.md` is the first page of the folder and shows level 1 (D101). Its
blocks, in order:

1. The header, with `type: Map` and `x-ikarita-version`.
2. `# Map of this repository`
3. One fixed paragraph, on one line:
   ``ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.``
4. `## What the map did not look for` and its list (D46, below).
   Then, only when `notRead` has an item, `## Languages that the map
   cannot read` and one line `- <language>: <n> files` (`1 file`) for
   each item, in its order (D209, D230).
5. `## Descriptions` and its lines (D52, below).
6. For each App with a request, `## The path of a request`, the line `In
   <link of the App>:` and one line for each station, in the order of the
   path (33b, D783): `- The way in: <link> · URLs: <n>`, `- The code that
   answers: <link>`, `- The data: <link>`, `- The pages: <link>`, `- The files
   for the browser: <link>`.
   Then, when a route reaches a file, `## Addresses to check`: one line that
   says what the section of a page is, and what it leaves out (D793).
7. `## The top of the repository`, then the line `The top of the repository has <parts> and <relations>.`, with
   `parts` and `relations` of `LevelFacts` of level 1 (`9 parts`,
   `1 part`; `12 relations`, `1 relation`).
8. The picture of level 1, or the fixed sentence of a level above the
   limit (see [The pictures](/spec/09b-committed-map-pictures.md)).
9. The list of the parts by row.

## What the map did not look for

One item for each different `text` of `notLookedFor`, in the order of the
model (by text in byte order) (D46):

```text
- <text>
```

The text is written as it is, as plain markdown. This is safe because
the readers and the core give only fixed texts, and each fixed text of
`notLookedFor` has none of these: `*`, a backtick, `[`, `]`, `<`, `>`,
`\`, `~`, `#`, `|`, a `_` at the start or at the end of a word, and a
text of the form `:word:` (a GitHub emoji). Each reader and the core give
their fixed texts as one list (with `entries of <pattern> over the limit
of the map` for each pattern identifier). A test checks each text of each
list, and that each text of the map of each example is in a list. A
reader that adds a text that breaks this rule fails that test. Three texts
have something of the repository in them
([39d](/spec/39d-nothing-silent.md)): the name of a table in `the table
<name>, which no CREATE TABLE of the repository makes`, and a number in the
two lines `<number> more …`. Such a name has only ASCII letters, digits and
`_`, starts with a letter and does not end with `_`, so it is safe too. With no
entry in `notLookedFor`, the section has the line `None.`. When
entries with that text have places, one sub-item for each place follows
the item, in the order of the model:

```text
- files with a syntax error
  - [`crates/shop-api/src/old.rs`](../../crates/shop-api/src/old.rs)
  - [`tools/sync/main.go:3`](../../tools/sync/main.go#L3)
```

An entry with a null place adds no sub-item. So a text with a null place
and also places is one item with the sub-items of the places.

## Descriptions

1. The line `<n> of <m> parts have no description.`, where m
   is the number of code parts of the map and n the number of them with
   no description (D52). Data stores are not counted. When n is 1:
   `1 of <m> parts has no description.`
2. The fixed line `The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.`
3. When n is not 0: one line for each code part with no description,
   sorted by stable name:

```text
- <link to its page> · <code link>
```

The code link is the place of `code` of the part. Reason: the skill tells
an agent to write a doc comment where the map says "no description yet" (D58). This list gives the agent each part and its file from one
page, and a git diff shows each part that gets a description.

# The page of a part

Each part has a page (D110). Its items are in this order (D113): the
header; the path; the heading and the facts (kind, output, code, tags);
"What it does"; "Entry points and pages"; "Uses", then "Used by", each
with the number of indirect parts; "Addresses to check" (only in an App
whose requests the map follows); "Neighbours" (the picture of the
neighbours); "Inside" (the picture when it is below the limit, then the
list of the parts by row). The kind
word, the name and the title are those of
[The pictures](/spec/09b-committed-map-pictures.md).

## The path

The first line after the header is the path (D41, D94): a link to the
README with the text `Map`, then a link to the page of each part that
contains the part, from level 1 down, then the title of the part, not as
a link. The separator is ` › ` (U+203A with a space at each side).

```text
[Map](../../../README.md) › [crate `shop-api`](../../shop-api.md) › [module `shop-api::routes`](../routes.md) › module `shop-api::routes::orders`
```

## The heading and the facts

```text
# <title>

- Kind: <kind word>
- Role: <role>
- Output: <outputs>
- Code: <code link>
- Tags: <tags>
```

- `<title>` has the name as a code span: ``# crate `shop-api` ``.
- `- Role:` is present only for an outside service and a job:
  `- Role: outside service`, `- Role: job` (D216).
- `- Output:` is present only when the part has an output that the kind word
  does not say ([09b](/spec/09b-committed-map-pictures.md), D249); several are
  joined with `, ` (`- Output: library, binary`).
- `- Code:` is the code link of the place of `code` (D28), with `#L` when
  the place has a line.
- `- Tags:` is present only when the part has tags: each tag as a code
  span, joined with `, `, in the order of the model.

## What it does

`## What it does`, then (D43, D52):

- **An app** with a `manifestDescription`: the line
  ``The `description` in `<manifest>`: <text>``, where `<manifest>` is the
  name of the file of its place, `Cargo.toml` or `package.json` (D231) (the text as a summary,
  on one line). When the crate also has a `docComment`, then the line
  `The doc comment:`, then the quote of its text. With only a
  `docComment`: the quote only. The page shows both texts (D117).
- **Another code part** with a `docComment`: the quote of its text.
- **An app with an item in `leftOut`**: after its texts, the quiet line
  of [The card](/spec/12e-page-card.md), for example
  `Not on the map: 3 tests, 1 script.` (D203, D232).
- **A code part with no description**: the line
  `No description yet.` (D52).
- **A data store**: one line for each fact, in the order of its facts
  (D52): `- <fact word>: <value>`. The value is a code span; the value of
  `defined-in` and of `wrangler-file` is a code link to that file. With
  no fact: the line `None.`.

### The quote of a doc comment

The text of a doc comment is markdown, already made uniform by the core
(see [The content of a part](/spec/02b-part-content.md)). The tool writes
it as a block quote, with only these changes, in this order:

1. Each tab becomes spaces, up to the next column that is a multiple of 4
   (the tab stop of CommonMark).
2. Find the fenced code blocks: a line that starts, after at most 3
   spaces, with at least three `~`, or at least three `` ` `` and no
   `` ` `` after them in the line (CommonMark), opens a block; the
   next line that starts, after at most 3 spaces, with at least as many of
   the same character, and has nothing else but spaces, closes it. When a
   block is still open at the end, add a line that closes it: the same
   character, as many times as in the line that opened it.
3. Each heading line outside a fenced code block (after at most 3 spaces,
   one to six `#`, then a space or the end of the line) gets two more `#`,
   to at most six. So `# Examples` becomes `### Examples`, under
   `## What it does`.
4. Each space at the end of a line is removed (09b: no space at the end
   of a line).
5. Each line gets `> ` at the start; an empty line becomes `>`.

Reason: the quote holds all of the text. A code block that the comment
does not close, an HTML comment `<!--` that it does not close, a `<pre>`,
a line `---` or `===` under a line of text: in markdown, each of these
ends with the quote, so it cannot change the rest of the page. The header
is never in danger: only the first block `---` of a file is the header.
The quote also tells the reader that the text comes from the code. The
headings go deeper so that the outline of the page stays right.

The limits, as written:

- A heading made with a line of `=` or `-` under a line of text stays as
  it is: it shows as a large heading inside the quote.
- The lines of a Rust code block that rustdoc hides (`# use x;`) show on
  GitHub.
- A link of rustdoc to an item (``[`Order`]``) has no target on GitHub and
  shows as text.
- A link reference definition in the text applies to the whole page. The
  links that the tool writes are inline links, so it cannot change them.

## Entry points and pages

`## Entry points and pages` (D33, D43). A data store has no such section.
The items are the entry points and the pages of the part and of each part
inside it, so that the page of a crate answers "where does a request
enter this crate". The entry points come first, in the order of the model
(by interface type, then label, then place), then the pages (by label,
then place):

```text
- <interface word> <label> · <owner link> · <code link>
```

- `<label>` is a code span; for a page the word is `Page`.
- `<owner link>` and its ` · ` are present only when the owner of the item
  is a part inside: a link to the page of the owner, with its title.
- `<code link>`: the place of the item, with `#L` and its line.
- With no item: the line `None.`

## Uses and Used by

`## Uses`, then `## Used by` (D43, D48, D49). The items are `uses` and
`usedBy` of `Neighbours` of the part, on the level that the part is on
(see [The core: levels](/spec/07b-core-levels.md)), sorted by the stable
name of the other part:

```text
- <link> · <exact or approximate> · <how> · <code link>
```

- `<link>`: the title of the other part, as a link to its page.
- `exact` when the field `exact` is true, else `approximate` (D48).
- `<how>` says how it was found (D48), with the words of
  [The pictures](/spec/09b-committed-map-pictures.md): the word of each fact
  of `found` of `direct`, each fact one time, in the order of `found`,
  joined with `, `. For the fact `binding`, each different `name` gives
  one ``binding `<name>` ``. Then, when `insideCount` is not 0:
  `, and <n> relations of parts inside` (`, and 1 relation of a part
  inside`). When `direct` is null: `<n> relations of parts inside`
  (`1 relation of a part inside`). These are the words of the card.
- `<code link>`: the first item of `found` of `direct`. When `direct` is
  null: the first item of `found` of the first relation behind the line
  (`behind` of the `LevelLine`, in its order). So each relation links to
  the code (D28).

After the items, when the number of indirect parts (`indirectUses`, or
`indirectUsedBy`) is not 0, an empty line and
`Indirect: <n> more parts, through the parts above.` (`1 more part`)
(D49). With no item, the section has the line `None.`

## Addresses to check

`## Addresses to check` (D791) says which addresses a person or an agent
must check after a change ([33a](/spec/33a-request-map.md)). Only a folder of
templates, a static folder and a file of code have it, and only when a route
reaches them:

```text
- `loans.php`: `/books/{id}`, `/members/{id}`, approximate: `/books`
```

- A folder of templates has one line for each file that is in no part
  inside. A file of code has one line, with no name.
- The page of a Go package has one line for each file directly in its folder
  that a route can reach, because these files have no page (D875).
- The page of an App with no fixed folder names (33c) has one line for each
  file that is in no part, for example a template of a Rust app or a file with
  SQL. The line has the complete path (D871).
- For an app whose folders are its addresses, a page is an address too, and
  a page that is its own address does not count as an address to check
  ([33g](/spec/33g-request-map-nextjs.md), D921).
- An address is there one time, with no method. The exact ones and the
  approximate ones have a limit of 16 each (D956): `More than 16 routes`, and
  `approximate: more than 16 routes`. So many approximate ones never hide the
  exact ones. The section has no total.
- A file whose routes are only its own entry points has no section, and the
  file of the routes has none. In a Rust app the files that join the routers
  have one: a route passes each of them (D872).

## Neighbours

`## Neighbours`, then the picture of the neighbours, or the fixed
sentence above the limit, or `None.` when `uses` and
`usedBy` are both empty (see
[The pictures](/spec/09b-committed-map-pictures.md)) (D40, D114).

## Inside

Only for a part with parts inside (D41, D113): `## Inside`, then:

1. The line
   `This part has <a> inside, <b> outside and <c>.`, with `parts` and
   `outside` and `relations` of `LevelFacts` of its level:
   `<a>` is `5 parts` (`1 part`), `<b>` is `4 related parts`
   (`1 related part`), `<c>` is `13 relations` (`1 relation`).
2. The picture of the inside, or the fixed sentence of a level above the
   limit.
3. The list of its parts by row (see
   [The pictures](/spec/09b-committed-map-pictures.md)).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D28 | Links; The heading and the facts; Uses and Used by; Entry points and pages |
| D33 | Entry points and pages |
| D40 | Neighbours |
| D41 | The path; Inside |
| D43 | The page of a part (the same items as the card) |
| D46 | What the map did not look for |
| D48, D49 | Uses and Used by |
| D52 | Descriptions; What it does |
| D58 | Descriptions (the list for the skill) |
| D94 | The path |
| D101 | The README page |
| D110, D113 | The page of a part |
| D114 | Neighbours; Inside |
| D117 | What it does (both texts of a crate) |

# Related

- [The committed map](/spec/09a-committed-map.md)
- [The committed map: pictures](/spec/09b-committed-map-pictures.md)
- [The committed map: examples](/spec/09d-committed-map-examples.md)
- [The committed map: more examples and the tests](/spec/09e-committed-map-tests.md)
- [The content of a part](/spec/02b-part-content.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The card](/spec/12e-page-card.md)
