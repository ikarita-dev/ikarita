---
type: Spec
title: "ikarita v0 spec — the committed map: words, pictures, rows and bytes"
description: "Specifies the words of a page, the Mermaid pictures of the committed map, the limit above which a picture is not drawn, the list of the parts of a level by row, and the byte rules of each file of docs/ikarita/."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-18T02:19:17+09:00" }
---

This file is the second of five files on the committed map. It specifies
the words of a page, the three Mermaid pictures (the picture of level 1 in the README, the
picture of the neighbours of a part, and the picture of the inside of a
part), the limit of a picture, the list of the parts of a level by row,
and the byte rules that apply to each file of `docs/ikarita/`.

The boxes and lines of a level, the neighbours of a part and the counts
come from [The core: levels](/spec/07b-core-levels.md), always with no
compared map. The rows come from
[The places: boxes and rows](/spec/08a-places-rows.md). The file names and
the header are in [The committed map](/spec/09a-committed-map.md); the links
and the code spans are in [The pages](/spec/09c-committed-map-pages.md).

# The words of a page

| Thing | Word |
| --- | --- |
| kind | `word` of the part, from the map data (D32, D204): `crate`, `module`, `Go module`, `Go package`, `D1 database`, `R2 bucket`, `KV namespace`, `queue`, `Durable Object` |
| role | `outside service`, `job`; no word for the other roles (D216) |
| output | `library`, `binary`, `Worker`, `desktop app`, `website` (D36, D227), only when the kind word does not say it ("No double word", below); several are joined with `, ` in the order of the model |
| interface type | `REST`, `MCP`, `UTCP`, `CLI`, `Worker`, `Desktop` (D111); `Page` for a page |
| exact | `exact` or `approximate` (D48) |
| fact of a relation | `Cargo dependency`, `Go import`, `package dependency`, `import`, `` `use` line ``, `path in the code`, and for `binding`: ``binding `<name>` ``, where `<name>` is `name` of the item of `found` (the same words as the card) |
| fact of a data store | `Binding`, `Database name`, `Bucket name`, `Queue name`, `Class name`, `Defined in`, `Script name`, `Environment`, `Producer`, `Consumer`, `Worker`, `Wrangler file` |
| no description | `No description in the code.` (D52) |

The **name** of a part is the text after the kind word in its title. It is the
text after the first `:` of the stable name; when that is `.` (the root
folder), it is the label:

| Kind | Name | Example |
| --- | --- | --- |
| crate | the crate key | `shop-api`, `xtask@tools/release` |
| module | the stable name after `module:` | `shop-api::routes::orders` |
| Go module | the label | `tools/sync`, `example.com/fleet` |
| Go package | the stable name after `go-package:` | `tools/sync/internal/supplier` |
| data store | the stable name after `<kind>:` | `shop-production`, `CACHE@workers/a` |

The **title** of a part is its kind word, one space and its name:
`crate shop-api`, `module shop-api::routes::orders`. In a page, the name
in a title is a code span: ``crate `shop-api` ``.

# The pictures

GitHub draws only Mermaid (D26). The markdown has the structure view only
(D40): the picture of level 1, the picture of the inside of each part with
parts inside (D41), and the picture of the neighbours of each part (D40).
A picture is drawn only when it is not above the limit (D100, D114).

Each picture is a fenced block. Its first line is ```` ```mermaid ````, its
second line `flowchart TB`, its last line ```` ``` ````. Each other line
has two spaces at the start; a box inside a `subgraph` has four.

## The identifier of a box

The identifier of a part in Mermaid comes from the path of its page (see
[The committed map](/spec/09a-committed-map.md)), without `.md`. Each
character of that path is written as:

| Character | Written as |
| --- | --- |
| `a`–`z`, `0`–`9` | itself |
| `-` | `_` |
| `/` | `__` |
| `_` | `_U` |
| `.` | `_D` |
| `~` | `_T` |
| `+` | `_P` |
| `@` | `_A` |

Examples: `crate/shop-api` → `crate__shop_api`;
`crate/shop-api/routes/orders` → `crate__shop_api__routes__orders`;
`data-store/kv-+cache` → `data_store__kv__Pcache`;
`go-module/tools-sync/@root` → `go_module__tools_sync___Aroot`.

The identifier is valid in Mermaid: it has only letters, digits and `_`,
it starts with a letter, and it is never a word of Mermaid (`end`,
`graph`, `subgraph`, `class`, `style`, `click`), because it starts with
`crate__`, `go_module__` or `data_store__`. It is unique, because the path
is unique and the change can be read back: an upper case letter is never
in a path, so `_` and an upper case letter is always one escaped
character; in a path, each `-` has a character that is not `-` and not
`/` on each side, so a run of `_` before a character that is not an upper
case letter is `-` (one) or `/` (two). The identifier does not change
when other parts change, so a diff of a picture shows only the changed
boxes and lines.

## The box of a part

```text
  <identifier><open><label><close>[:::<class>]
```

| Role | Form | Open, close | Shape | Today |
| --- | --- | --- | --- | --- |
| app | `plain` | `(` `)` | a box with round corners | crate |
| app | `cut` | `{{` `}}` | a hexagon | Go module |
| inside | `plain` | `[` `]` | a box | module |
| inside | `cut` | `[[` `]]` | a box with a bar at each side | Go package |
| data | `plain` | `[(` `)]` | a cylinder | data store |
| outside | `plain` | `[/` `/]` | a box that leans | none |
| job | `plain` | `>` `]` | a box with a cut at its left side | none |

The shape says the role (D29, D98, D204, D215). The **label** is in double quotes. It is the kind word, then the name (for a part inside
an app: its label), then ` · ` and the outputs when the part has one:

| Kind | Label text | Example |
| --- | --- | --- |
| crate | kind word, name, then ` · ` and the outputs | `crate shop-api · Worker` |
| module | `module` and its label | `module routes` |
| Go module | `Go module` and its name | `Go module tools/sync` |
| Go package | `Go package`, its label, ` · ` and its output | `Go package internal/supplier · library` |
| data store | kind word and its name | `D1 database shop-production` |

Several outputs are joined with `, ` (`crate shop-cli · library,
binary`). The separator is ` · ` (U+00B7 with a space at each side).

**No double word** (D242, D249). An output that the kind word already says
is not written, in the label, in the line of a part and in the line
`- Output:`. The rule is the one of a box
([The page: the map](/spec/12b-page-map.md)): the kind word contains the
word of the output, in any case, or the output is `binary` and the kind
word contains `program`. So the label is `Vite website web`, and not
`Vite website web · website`; `Next.js app web · website` stays.

**The escape of a label.** In the label text, each of these characters is
written as `#`, its decimal number and `;`: `"` (`#34;`), `#` (`#35;`), `&`
(`#38;`), `<` (`#60;`), `>` (`#62;`), the backtick (`#96;`), and each
character U+0000 to U+001F and U+007F. Each other character stays as it
is, also outside ASCII. So a label is always plain text: Mermaid does not
read HTML or markdown in it, and the quotes always close.

## The line of a relation

```text
  <identifier of from> --> <identifier of to>
  <identifier of from> -.-> <identifier of to>
```

`-->` (a solid line) when the line of the level is exact; `-.->` (a dashed
line) when it is approximate (D48). The line has the arrow head at the
used part. The text of a line has no label.

## The order of the lines of a picture

1. ```` ```mermaid ```` and `flowchart TB`.
2. The boxes that are not in the `subgraph`, sorted by stable name in
   byte order.
3. For the picture of the inside only: `subgraph <identifier> ["<label>"]`
   with the identifier and the label of the open part, its boxes (four
   spaces at the start), sorted by stable name, then `end`.
4. The lines, sorted by the stable name of `from`, then of `to`.
5. `classDef this stroke-width:3px` when a box has the class `this`.
6. `classDef outside stroke-dasharray:4 3` when a box has the class
   `outside`.
7. ```` ``` ````.

The class `outside` gives a dashed border, with no colour, so that the
picture reads well on the light and on the dark ground of GitHub. A
picture has no `click` line: GitHub does not run it. The links to the
pages and to the code are in the lists of the page (D28).

## The three pictures

| Picture | Where | Boxes | Lines | Classes |
| --- | --- | --- | --- | --- |
| Level 1 | the README, `## The top of the repository` | each part of level 1 | each line of level 1 | none |
| Inside | the page of a part with parts inside, `## Inside` | the parts inside, in the `subgraph` of the open part; each outside box of the level, outside it | each line of the level | `outside` on each outside box |
| Neighbours | each page of a part, `## Neighbours` | the part, and each part of its `uses` and `usedBy` | each line of the level between the part and a neighbour | `this` on the part; `outside` on a neighbour that is an outside box of the level that the part is on |

"The level that the part is on" is the level of its parent, or level 1
(see [The core: levels](/spec/07b-core-levels.md)). A neighbour that both
uses the part and is used by it is one box with two lines. The open part
is never a box in its own picture: it is the `subgraph` (D95).

# The limit of a picture

A large picture does not read well in the width of a GitHub page: it gets
too wide. One limit applies to each picture (D114). A picture above the
limit is not drawn; the lists always carry the facts (D100, D114).

The picture of a level (level 1, and the inside of a part) is drawn only
when all three are true:

1. **Boxes** ≤ 10. For level 1, the parts of level 1. For the inside, the
   parts inside and the outside boxes; the open part is the `subgraph`
   and does not count.
2. **Lines** ≤ 20: the lines of the level.
3. **Rank** ≤ 5. Make these groups of boxes, and take the largest: the
   code parts of each rank of
   [The places: boxes and rows](/spec/08a-places-rows.md), one group for
   each rank, before ranks share a row or a row is cut at 6; the data
   stores of the level; the outside boxes of the band `uses-level`; the
   outside boxes of the band `used-by-level`. Mermaid puts each of these
   groups on one level of its picture, so the largest group gives the
   width.

The picture of the neighbours is drawn only when the part has at most 5
parts in `usedBy` and at most 5 parts in `uses`. Mermaid puts the first
above the part and the second below it, so each rank has at most 5 boxes.

The numbers 10, 20, 5 and 5 are each defined in one place in the code.
They were measured with Mermaid 11 at a page width of 830 points: with
more, a box gets narrow and its text is smaller than 10 points (D123).

When a picture is not drawn, its place has one fixed sentence:

| Picture | Sentence |
| --- | --- |
| a level | ``The picture is too large for this page. Run `ikarita open` to see it in the interactive page.`` |
| neighbours | ``This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.`` |

When the part has no neighbour, `## Neighbours` has the line
`None.` and no picture. A level with no part has no picture
and no sentence.

# The list of the parts by row

The page of a level always has the list of its parts by row, also when it
has a picture (D100). The list has one form in both cases, so that a page
does not change its form when a level crosses the limit.

1. A fixed paragraph, on one line. In the README:
   `The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.`
   In `## Inside`, the same without its last sentence (only level 1 has
   data stores). From `0.1.0-alpha.7`, when level 1 has an outside
   service, the last sentence is `The data stores and the outside services are in the last rows.`;
   when it has a job, the sentence `The jobs are in the first rows.`
   follows (21d).
2. For each row: an empty line, the heading `### Row <n>`, an empty line,
   then one line for each part of the row.

**The rows** are the rows of the boxes of now of
[The places: boxes and rows](/spec/08a-places-rows.md), with no compared
map: the rows that hold boxes of the band `code` or `store`. The rows of
outside boxes and the row of the open part are not in the list. `n`
counts these rows from 1, from the top. The data stores are in their own
rows, the last ones of the level (D92).

**The parts of a row** are sorted by stable name, not in the order of the
interactive page. Reason: the order in a row comes from the sweeps of the
places, and one new line can change it; an order by stable name keeps the
diff small.

**The line of a part:**

```text
- <link> · <outputs> · <summary> · uses <u>, used by <b>
```

- `<link>`: the title of the part, with its name as a code span, as a link
  to its page.
- `<outputs>`: the output words joined with `, `; the item and its ` · `
  are absent when the part has no output, or none that the kind word does
  not say.
- `<summary>`: the summary of the part (see
  [The committed map](/spec/09a-committed-map.md)).
- `<u>` and `<b>`: the number of items of `uses` and of `usedBy` of its
  neighbours on this level (outside boxes included).

Example:

```markdown
- [crate `shop-api`](crate/shop-api.md) · Worker · The public API of the shop. · uses 4, used by 0
```

**The diff.** When a part moves to a different row, its line moves: one
line removed and one line added. When a new row appears in the middle,
the lines of the rows below it stay as they are; only the headings move.
A change of a summary or of a count changes only the line of that part.

# The byte rules

These rules apply to each file of `docs/ikarita/`. They make the same code
give the same bytes on each computer (D69), and they keep each diff and
each merge small: one file for each part, one item on each line, in a
fixed order (D72).

- UTF-8 with no byte order mark. Each line ends with LF, never CR LF. The
  file ends with exactly one LF.
- No space and no tab at the end of a line. No tab anywhere.
- One empty line between two blocks (the header, the path, a heading, a
  paragraph, a list, a picture, a quote). Never two empty lines together.
  No empty line at the start, or before the end.
- The tool never wraps a line. A long item, a long paragraph and a long
  summary each stay on one line.
- One item on each line. Each list has the fixed order that its rule
  gives; each sort is in byte order of the UTF-8 bytes of the stable name,
  unless a rule says otherwise.
- Nothing from the computer: no date, no time, no commit, no name of the
  repository or of a remote, no absolute path, no user name, no value of
  an environment variable (D69).
- No version of the tool, except `x-ikarita-version` in the README (D154).
- The text of the description of a part changes only as
  [The pages](/spec/09c-committed-map-pages.md) says.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D26 | The pictures |
| D32, D36, D48, D52, D111 | The words of a page |
| D29, D98, D204, D215, D216 | The box of a part (the shape of each role) |
| D28 | The order of the lines of a picture (no `click`; the links are in the lists) |
| D40, D41 | The pictures; The three pictures |
| D48 | The line of a relation |
| D69 | The byte rules |
| D72 | The byte rules; The list of the parts by row (the diff) |
| D92 | The list of the parts by row (the rows) |
| D95 | The three pictures (the open part is the `subgraph`) |
| D100 | The limit of a picture; The list of the parts by row |
| D114 | The limit of a picture |
| D123 | The limit of a picture |
| D154 | The byte rules |
| D242, D249 | The box of a part (no double word) |

# Related

- [The committed map](/spec/09a-committed-map.md)
- [The committed map: pages](/spec/09c-committed-map-pages.md)
- [The committed map: examples](/spec/09d-committed-map-examples.md)
- [The committed map: more examples and the tests](/spec/09e-committed-map-tests.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
