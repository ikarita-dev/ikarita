---
type: Spec
title: "ikarita v0 spec — the interactive page: the card"
description: "Specifies the card of the selected part: when it shows, where it lies, each section in order with its exact words, what the map did not look for in the code of the part, how a place in the code shows and when it is a link, the large card and the folded card."
tags: [ikarita, spec]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T16:43:53+09:00" }
---

This file specifies the card: the detail of the selected part (D43). It
specifies its sections, the words, how a place in the code shows (D28),
and the large card (D102). The neighbours of a part come from
[The core: levels](/spec/07b-core-levels.md); the age of a description
and its words come from [The age of a description](/spec/13b-description-age.md).

# When the card shows

**From `0.1.0-alpha.6`** a folder box has a card of its own ([The folder map: the layout](/spec/20b-folder-pictures.md), "The card of a folder", D255).

- The card shows when a part is selected, in each view (D43): a box that
  the view shows, or the open part (the box of the open part). With no
  part selected, there is no card.
- The small card lies over the right side of the stage, 10 px from the
  top and from the right, 42 px from the bottom (above the line of facts),
  380 px wide (D96). The parts of the map do not move when the card opens
  or closes, and the zoom stays (D96); the page only moves the picture to
  show the selected box at the left of the card. From `0.1.0-alpha.8`
  (D331), a fit with the small card (`Fit`, a new level, a new size of
  the window, the card that opens or closes) keeps the zoom of a fit
  with no card, so the text of the boxes stays readable; a part of a
  wide level can be under the card, and the head of the frame stays at
  the left side of the stage
  ([The map of a level](/spec/12b-page-map.md), "The fit" and "Showing a
  box").
- Each section is as high as its content: the card scrolls, and no section
  cuts its text (D1112).
- From `0.1.0-alpha.8` (D332, issue 13), the wheel over the card scrolls
  its body; the picture does not move.
- The card: background `--raise`, a 1 px border `--text`, no shadow,
  square corners (D98). Its body scrolls: padding 18 px 20 px 28 px. A new
  selected part starts at the top of the body.
- The card has the role `region` and the label `Card of <label>`.

## The card of a removed part

In the change view, a removed part can be selected. Its card shows the
part of `removedParts` of the change data
([The core: the change](/spec/07c-core-change.md)): the head (the label
through a line, then the kind word and the chips of its outputs), then "What it
does" (its description, or its facts for a data store) with no age, then
the line `Removed since <short>.` (12px, `--quiet`, the last paragraph of
that section), where `<short>` is the first 7 digits of the commit of the
compared point
([The compared point](/spec/13a-compared-point.md)). "Uses" and "Used by"
each show `None in this picture.` The card has no "Open" button, no "Entry
points and pages", no "Not looked for here", and "Code" shows the place of `code` in the map of the
compared point (the rule of `before`, below).

# The sections, in order

All parts of the card use the monospace font of the page, 13px, `--text`.
A section has a 1 px border `--line` at its top, padding 14 px 0 2 px,
14 px of space above it, and a heading: 700 10.5px, capitals, letter
spacing 0.05em, `--quiet`. A heading with a count has the count in a chip
after it (600, background `--panel-3`, a 1 px border `--line`, padding 0
5 px, `--soft`). A section with nothing in it is not shown, except
"Uses", "Used by" and "Code".

## The head of the card

1. The label, the heading of the card (`h2`): 700 18px, line height 1.3,
   letter spacing −0.02em, wrapped at any character. In the change view,
   the label of a removed part has a line through it.
2. Under the label, 5 px below it, the kind line: the sign of the role
   when it has one and the kind word (as on the box), then one chip for
   each output that the kind word does not say (D242). The name comes
   first on each card, and the kind line is smaller and dimmer under it
   (D270). The box of the picture keeps the kind word above the label.
3. In the change view and in the impact view, the word of the mark of the
   part, and the word `description not updated` when the part has that
   mark ([The views](/spec/12c-page-views.md)); 6 px apart, 10 px of space
   below. They are the words of its box on the drawing (for the open
   part, of the box of the open part), with the look that they have on
   the box. The selected part of the impact view is the part of the walk,
   which has no mark, so this line shows only in the change view.
4. The buttons, 8 px apart:
   - `Open · <n> parts inside` (`Open · 1 part inside`), the main button,
     for a part of the level that has parts inside. It opens the part. n
     and the cases with no button are those of the button `<n> inside ›`
     of [The map of a level](/spec/12b-page-map.md).
   - `Go to this part`, the main button, for an outside box. It shows the
     part: the level that it is on, with the part selected.
   - `Read the file`, for a part whose place is in a file. It opens the text
     of this file; only a page of the local server has it
     ([34a](/spec/34a-read-files.md), D811). A page with no server has the
     link `Read the file on GitHub` in its place, with the same look, when
     the place has an address (D1111).
   - `Open the folder on GitHub`, for a part that is a folder, when the
     folder has an address (D1113, D1115). On the page of the local server
     too: the text of a folder does not exist. With no address there is no
     button. A part is a folder when its name is the path of a folder: a
     folder of code, of settings, of templates or of static files, a package
     of Go, and an app or a package of JavaScript, PHP, Python, Ruby or Go. A
     crate has a name and not a path, so its folder is the nearest one above
     its code with a `Cargo.toml`. An app at the root opens the folder of the
     repository. A module of Rust, a binary, a data store and an outside
     service are not folders: they keep `Read the file`.
   - `Close`, always. It removes the selection; the card closes at each
     size.
   A button: a 1 px border `--line-bright`, background `--panel`, padding
   5 px 11 px, 600, `--text`; under the pointer: border `--quiet`,
   background `--panel-3`. The main button: background and border
   `--accent-fill`, text `--bg`; under the pointer, opacity 0.88.

The head has 52 px of space at its right for the two buttons at the corner.

## What it does (a code part)

A part with an entry in a description file shows that text first, with the
line "Written by <who> on <date>, for commit <7 digits>." The commit is a
link when the links to the code are links ([29a](/spec/29a-description-file.md), D516, D517, D592),
also a part that is not code. A served page has `Edit`
([29c](/spec/29c-description-file-page.md), D524).

The heading is `What it does`. Its content:

- A part inside an app, and an app with no output (today a module, a Go
  package and a Go module): the text of its doc comment, 13px,
  `--soft` (D52).
- An app with an output (a crate, a package of JavaScript): both texts (D117), each as a block with a small label (12px,
  `--quiet`): `From <manifest>`, then the `description` of the manifest,
  where `<manifest>` is `file` of `manifestDescription`, for example
  `From Cargo.toml` or `From package.json` (D231);
  `From the doc comment`, then the doc comment (D147). A block whose text is null
  is not shown.
- A part with a null description (D52): `No description yet.` in normal
  text and `--text`, then the quiet line (12px, `--quiet`) `Your agent
  will describe this part the next time it changes it.` In a page that
  the local server serves, the button `Add a description` follows
  ([29c](/spec/29c-description-file-page.md)).
- After the texts, for an App with an item in `leftOut`, the quiet line
  (12px, `--quiet`; D203, D232): `Not on the map: ` and each reason of
  the App with its number of files, joined with `, `, and a `.`, for
  example `Not on the map: 50 tests, 26 scripts, 4 helpers, 4
  configuration files.` The words of a reason, for one file and for more:
  `test`/`tests`, `benchmark`/`benchmarks`, `example`/`examples`,
  `story`/`stories`, `script`/`scripts`, `helper`/`helpers`, then
  `configuration file`, `generated file`, `built file`, `file of types`,
  `minified file`, `third-party file` and their plural.
- After the texts, the age of the description, in one paragraph (12px,
  `--quiet`; `--earth` when the part has the mark "description not
  updated" in the change view). The words and the values are those of
  [The age of a description](/spec/13b-description-age.md) (D53). A part with a null
  description has no age. In the page of the local server the texts show
  first and the age comes after them (D974).

A text of a doc comment shows as plain text: an empty line starts a new
paragraph; the other line ends become spaces; a line that starts with
```` ``` ```` or `~~~` starts or ends a block that shows as it is, in the
code style, with its line ends; a text between two backticks shows in the
code style without the backticks. No other markdown is read: a `#`, a `*`
or a link shows as written.

## The cards of the picture of a request

- **Each part of an App whose requests the map follows** has, first in the
  views Change and Impact, the section `Addresses to check` (33a, "What a
  change means"; D790, D792).
- **The way in** (a part with the fact `urls`) has the section `All routes`:
  the field `Paste or type a URL`, then the routes of the App by the file that
  answers them. A route has its path and its methods at the left, and the
  page that it shows at the right (`—` for none). The field takes a complete
  address, a path or a part of one, and `{x}` and `*` stand for any text. A
  click on a route follows its address (35a), and the name of the file
  selects the file. When other files of the App have routes too, the section
  says how many of the URLs are in this one (D1071).
- **The folder of the settings and a folder of templates** have the section
  `Inside`: their files, each with what it chooses (`chooses MySQL`) and how
  many files use it. Never a value.
- **A quiet box** has the section `Why it has no part on the map` with its
  reason, then `Inside` with its files and their reasons (D759).
- **A row of `Inside`** does what the same row of the list "Parts" does
  (D1113): a part and a folder with a box show their card; a file with no part
  opens, over the map on the page of the local server, else on GitHub in a new
  tab with the sign `↗`. A folder with no card and with rows opens in the
  same list, under its name. A folder with no rows (the map does not look
  inside) opens on GitHub. With no server and no address the name is
  only text. The words of a row show only when they are not the reason of the
  folder that holds the row: `CI` on each file of `workflows/` says nothing
  new.
- A list shows 30 rows, then `and N more` (D314).

## Facts (a part that is not code)

The heading is `Facts`. One line for each fact of a data store, an outside
service or a job, or `None.` in italic when it has no fact, in the
order of [The parts](/spec/02a-parts.md), as `<word> <value>`, the value
in the code style, `--soft`, 2 px of padding above and below. Such a
part has no section "What it does": its facts describe it (D52).

From `0.1.0-alpha.8` a web address has the card of an outside service,
the words `host`, `address` and `calls` are there, a part with a host has
one more line of what is not known, and `Entry points and pages` shows
the first 30 items, then `and N more` ([22d](/spec/22d-addresses-view.md),
D308, D314).

From `0.1.0-alpha.7` a service, a database, a data store and a job also
have the section `Not known from the code` after `Facts`, with the fixed
lines of [21d](/spec/21d-services-view.md) (D283), and the words of the
new facts are there.

**A content folder and a static folder** ([28a](/spec/28a-content-and-static-folders.md),
D503) have the section `Facts` too, in place of `What it does`, and no
section `Not known from the code`. `shown at (approximate)` has one item
on each line. In the change view, the first fact lists the changed files:
`7 files changed:`, then at most 5 paths, one on each line, then `+2 more`
(D507), which opens the other paths (D1113). The line "Code" shows the folder, with `/` at its end, and links
to `tree/<commit>/<path>/`; so does the line "Code" of each other part that
is a folder, but not of an app, whose line names the file that makes it an app
(`package.json`, `src/lib.rs`), and not of the root (D1115). A folder has no
link when each of its files on the map is new or changed since the commit: the
map then does not know that the commit has this folder.

## Tags

The heading is `Tags`. One chip for each tag: 600 11px, background
`--panel-3`, a 1 px border `--line`, padding 0 7 px, `--soft`, 6 px apart.

## Entry points and pages

The heading is `Entry points and pages`, with the count of the items. The
items are the entry points and the pages of the part and of each part
inside it, at each depth, as the page of the part in the committed map
lists them ([The committed map: pages](/spec/09c-committed-map-pages.md)):
first the entry points, in the order of
[The content of a part](/spec/02b-part-content.md) (by interface type,
then label, then place), then the pages (by label, then place)
(D33, D43, D111). One row for each item:

- the badge of its interface type (`REST`, `MCP`, `UTCP`, `CLI`, `Worker`,
  `Desktop`), or `Page` for a page: the look of a badge of a box, at least
  34 px wide, centred;
- the label: 500 12px. An address that the map can follow is the link of its
  row: only its text (`/bikes/[id]`, `GET /api/bikes`, and `/books` with no
  `ANY`), with no border and no other word, in the look of a link ("A place in
  the code"). A click follows it (35a, D890, D1171). For the keyboard and a
  screen reader it is a button with the title `Follow this address` and the
  name `Follow <URL>`. An address that the map cannot follow is a text, never a
  button;
- when the owner of the item is a part inside: on its own line, the owner as a
  quiet link (its kind word, a space, its label; 11px, `--quiet`), with the
  click of a related part ("Uses, Used by");
- in the change view, a chip `new` or `removed` when an `ItemChange` of
  `entryPoints` or `pages` of the `PartChange` of its owner marks the item
  so ([The core: the change](/spec/07c-core-change.md)): 600 11px, the
  colour of the mark as text and border, the wash as fill; an item is the
  item of an `ItemChange` when all their fields are equal;
- on its own line, 40 px from the left, its place in the code (below). Below
  an address that the map can follow, the place is a quiet link: the colour of
  the text, and an underline only under the pointer or with the focus (D1171).
  Below any other row it is the only link, so it has the full look of a link.

The card of an App, and each list with more than 30 items, has the field
`Paste or type a URL` above the rows when the map can follow an address in it
(D891). It is the field of the card of the routes: the list shows the items that
match, the count is their number, and Enter follows the address when one is left.

In the change view, the list also has each removed item: the `item` of
each `ItemChange` with `removed`, of the part and of the parts inside
(also a removed part inside), in the same order, with its place in the
map of the compared point. In the other views it has only the items of
now.

## Uses, Used by

The headings are `Uses` and `Used by`, each with the count of its items.
The items are `uses` and `usedBy` of the neighbours of the part
([The core: levels](/spec/07b-core-levels.md)), in their order. The page
makes them from the lines of the level
([Sharing](/spec/14a-sharing.md), "The neighbours on the page"). The card
of the open part shows the neighbours of its box on the level above. Each
item is a row, padding 5 px 0 6 px, with a 1 px dashed border `--line`
between two rows:

1. A sample of the line, 26 px wide, 2 px, `--accent` at strength 0.55,
   solid when `exact`, dashed when not (D48). Its tooltip is `exact` or
   `approximate`.
2. The other part as a link: its kind word (as on a box), a space, its
   label; 600 12.5px, `--text`, underline under the pointer. A click: when
   the part has a box in the view, it selects that box; else it shows the
   part (the level that it is on, with the part selected).
3. How it was found (D48), 12px, `--quiet`: `exact` or `approximate`,
   then `: ` and the words of the items of `found` of `direct`, in their
   order, each word one time, joined with `, `. Then, when `insideCount` is
   not 0: `, and <n> relations of parts inside` (`, and 1 relation of a
   part inside`); without `direct`: `<n> relations of parts inside`.
   Example: `exact: Cargo dependency, and 4 relations of parts inside`.
4. Under it, one place in the code for each item of `found` of `direct`
   (D28).

The lists show the neighbours of now only. A removed relation has no row:
the change view shows it on the map, as a removed line.

| `fact` | Words |
| --- | --- |
| `cargo-dependency` | `Cargo dependency` |
| `go-import` | `Go import` |
| `use-line` | `` `use` line `` |
| `path` | `path in the code` |
| `binding` | ``binding `<name>` ``, where `<name>` is `name` of the `Found` ([The map data](/spec/02c-map-data.md)); two `Found` with two names give two words, for example ``binding `DB`, binding `FILES` `` |

The same five words are in
[The committed map: pictures](/spec/09b-committed-map-pictures.md).

After the rows, when the number of indirect parts is not 0:
`Indirect: <n> more parts, through the parts above.` (`1 more part`)
(D49). With no item: `None in this picture.` in italic, `--quiet`.

## Code

The heading is `Code`. The place of `code` of the part (D28), then a line
`Stable name: ` and the stable name in the code style (12px, `--quiet`).

## Not looked for here

The entries of `notLookedFor` with a place that belong to the part
(D186). It is the last section of the small card, after "Code", and the
last of the left column of the large card. It shows only when the part
has an entry. The heading is `Not looked for here`. Each text
shows one time, in the order of `notLookedFor` (12px, `--soft`), with each
of its places under it as a place in the code (below).

An entry belongs to one code part, never to a data store: the part whose
`code` is the file of the place with a null line; else the part with the
deepest folder that holds the file. The folder of a crate, a Go module and
a Go package is the folder of the tree
([The tree and the path](/spec/12d-page-tree-path.md)); a Rust module
`a/b.rs` or `a/b/mod.rs` holds the folder `a/b`; an inline module holds
no folder. An entry that no part holds shows on no card. An entry with no
place is general: the guide of the site lists the general entries of the
core (page "Read the map", "What is not on the map"), and a test checks
that list. The README page of the committed map lists each entry (D46).

For example, in a crate `shop-parse` with `src/lexer.rs` and
`src/bin/repair.rs` that do not parse, the card of the module `lexer`
shows `files with a syntax error` with `src/lexer.rs`, and the card of the
crate shows it with `src/bin/repair.rs`.

# A place in the code

The card shows the place in the code of each part, each relation and
each entry point. A place shows as text: `<path>:<line>`, or `<path>` when the
line is null; 11px, wrapped at any character, selectable, so that the
reader can copy it. The text is a link only when `codeLinks` gives a web
address of the code at that exact place; this is the same in each mode
of the page ([The interactive page](/spec/12a-interactive-page.md)). A
local file address is never used: it does not work in a shared page and
it shows the folders of a computer.

```text
CodeLinks { now: string | null, before: string | null, notCommitted: [string] }
```

The tool fills `codeLinks` with these steps. It uses no network.

1. It reads the remote `origin` (`git remote get-url origin`, the first
   line of its output). With no such remote (git says `No such remote`),
   `now` and `before` are null. A git call of these steps that fails gives
   null too: the links never stop `open` or `share`.
2. It accepts only these forms, with an optional `.git` and an optional
   `/` at the end: `https://github.com/<owner>/<name>`,
   `ssh://git@github.com/<owner>/<name>`, `git@github.com:<owner>/<name>`.
   `<owner>` and `<name>` must match `[A-Za-z0-9._-]+`. Each other form
   (another host, a user name or a password in the address, a port, more
   names in the path) gives null for both. The tool never copies the
   address of the remote: it writes only the two names.
3. `now` is `https://github.com/<owner>/<name>/blob/<commit>/`, where
   `<commit>` is the full commit of `HEAD` (40 hexadecimal digits), when a
   branch of the remote contains it:
   `git for-each-ref --count=1 --format=%(refname) --contains=<commit> refs/remotes/origin/`
   prints at least one line (a remote `origin2` or a local branch does not
   count). Else null, because
   the web does not have that commit yet. A commit of 64 digits gives
   null: GitHub has no such commit.
4. `before` is the same, with the commit of the compared point, for the
   places of the map of the compared point. Null with no compared point.
5. `notCommitted` lists, sorted in byte order, each one time, each path
   that the `git status` call of "Now" in
   [The compared point](/spec/13a-compared-point.md) prints (both paths of
   a rename) and that is the path of a place of the map of now: the code
   of a part, an entry point, a page, a place of a relation, or a place of
   `notLookedFor`. Each other path is left out, because it is never a
   place on the page and its name can be private.

The page makes a link from a place with these rules:

- A place of the map of now: when `now` is not null and the path is not in
  `notCommitted`, the address is `now`, then the path with each name
  percent-encoded (each byte except `A`–`Z`, `a`–`z`, `0`–`9`, `-`, `.`,
  `_`, `~` as `%XX`, `/` between the names), then `#L<line>` when the line
  is not null. So the line number is always right: the file is the file
  of that commit.
- A place of the map of the compared point (a removed part, line or entry
  point): the same with `before`, and no test of `notCommitted`.
- A path with a name `.` or `..` is text only: a browser resolves these
  names, also as `%2E%2E`, and the link would go to another repository. No
  such path is in a map that the tool made (D1095).
- Else the place is text only (D146).
- The page accepts `now` and `before` only when they match
  `^https://github\.com/[A-Za-z0-9._-]+/[A-Za-z0-9._-]+/blob/[0-9a-f]{40}/$`;
  else it takes them as null. So a false snapshot cannot make a link to a
  different site.
- On the page of the local server, a plain click on a place of now opens the
  file over the map, also when the place has no address; it then is a button
  with the look of a link ([34a](/spec/34a-read-files.md), D1111). Reason: an
  address of a private repository gives an error page to a person who is not
  signed in, and the tool cannot know it with no network.
- A link opens in a new tab (`target="_blank"`, `rel="noopener
  noreferrer"`). Its colour is `--teal`, with an underline in
  `--line-bright` 2 px below the text; under the pointer the underline
  takes the colour of the text. A place that is text only is `--soft`, with
  no underline.
- A shared page uses the `codeLinks` of the moment of the snapshot (D89).
  `codeLinks` is a key of the snapshot
  ([Sharing](/spec/14a-sharing.md)), and its one exception to "no remote
  address": it holds only the two checked names, in the fixed form of
  step 3, never the address of the remote (D146).

# The large card

The card can become large (D102).

- The button of the size is in the top-right corner of the card: 28 ×
  28 px, 8 px from the top and from the right, a 1 px border
  `--line-bright`, background `--raise`, `--soft`; under the pointer:
  border `--quiet`, background `--panel-3`, text `--text`. Its icon is
  16 × 16, a line of 1.25 px in the colour of the text, square ends:
  to make larger `M9.5 6.5 13.5 2.5M9.5 2.5h4v4M6.5 9.5 2.5 13.5M2.5 9.5v4h4`;
  to make smaller `M13.5 2.5 9.5 6.5M9.5 2.5v4h4M2.5 13.5 6.5 9.5M2.5 9.5h4v4`.
  Its label and tooltip: `Make the card larger`, `Make the card smaller`.
- The large card covers the stage completely: the picture, the title, the
  line of facts, the size controls and the legend (D102). It has no
  border. The bar, the note and the aside with the tree stay (D102).
  These covered things are `inert`, and an open legend panel closes.
- Its body has padding 26 px 40 px 48 px. The content is in the centre, at
  most 1440 px wide (D102). The button stays at the top-right corner of
  the content: 10 px from the top, max(12 px, (width − 1520 px) / 2 +
  12 px) from the right. It does not scroll.
- When the content is 760 px wide or more, it has two columns (D102), with
  56 px between them: the head over both columns; at the left, "What it
  does" (or "Facts"), "Tags", "Entry points and pages", "Code" and "Not
  looked for here"; at the
  right, "Uses" and "Used by". When it is narrower, one column in the
  order of the small card.
- While the card is large, a click on a related part in the card, or on a
  row of the tree, shows that part in the large card (D102). The position
  changes as usual, but the picture behind does not move.
- The same button, or the Escape key, makes the card small again (D102).
  Then the map shows the level and the part of the card: a fit when the
  level changed, else the move that shows the selected box.
- `Close` closes the card at each size. The next card is small.
- The size of the card is not part of the position (D102, D81), and the
  browser does not keep it. A page always opens with the small card.

# The folded card

From `0.1.0-alpha.47` (D1076) a person can look at the picture behind the
card and lose nothing: the selection, the green lines, the address, the tree,
the scale and the place of the picture stay.

- The button `Fold the card` is 6 px left of the button of the size, with the
  same look and the icon `M3 12.5h10`. The head keeps 52 px free at its right
  for the two buttons.
- The folded card is one line at the same top right corner, 44 px high: the
  name in 15 px, the kind word, and one button with the icon `M4 6l4 4 4-4`,
  `Show the card`. It is as wide as its words, and at most as wide as the
  card (380 px). Only a line with no more room cuts a word, with `…`: a
  short kind (`FOLDER`) is always complete, a long name uses all other room,
  and when both are long the name has three fifths.
- The two words are the label and the tooltip of one button, with
  `aria-expanded`. So the focus stays on the button that shows the opposite.
- `Show the card` gives the same card at the same scroll place. The picture
  moves only when the selected box would be under the card, for example after
  a click on another box ([12b](/spec/12b-page-map.md), "Showing a box").
- Another box, from the map or the tree: the line shows its name, and the
  card stays folded.
- `Close`, Escape and an empty click keep their meaning: they end the
  selection, the address or the change, also when the card is folded. The next
  card is not folded. In the view Change, the list of the changes comes back
  complete.
- The card of an address ([35a](/spec/35a-follow-one-address.md)), the list of
  the changes and the card of a change
  ([36a](/spec/36a-where-and-why.md)) fold in the same way.
- The large card has no button `Fold the card`: it covers the complete stage,
  and `Make the card smaller` or Escape is the first step.
- The folded state is not part of the position, and the browser does not keep
  it. The page of `ikarita open`, a page in a file and a shared page have it.

## A name is never dead

**(D1113)** In each kind of card, a name of a file or a folder that is on the
map is a link or a button, not only a place with its line: the files of a fact
(`engine set in`, `defined in`, `7 files changed:`), the files and the folders
of `Where` in the card of a change, the path beside two files with one name,
the folders above a user of a service, and the page that an address can now
show. A file opens as a place does. A folder shows its card, or its page on
GitHub. A line such as `3 more files with no description yet` opens the list
of these files.

These names stay text: the stable name (the person copies it), the words of a
description, a name with its own link directly below it (a step of an address,
a page of `Entry points and pages`), how a relation was found (its two ends
have their links), and the manifest of a description, because the map
has only its last name. A name with no server and no address stays text too.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D28 | Uses, Used by; Code |
| D33, D111 | Entry points and pages (also of the parts inside) |
| D43 | When the card shows; The sections |
| D46, D186 | Not looked for here |
| D48 | Uses, Used by |
| D49 | Uses, Used by (indirect) |
| D52 | What it does; Facts |
| D392 | What it does (a part with no description) |
| D53 | What it does (the age) |
| D81 | The large card |
| D89 | A place in the code (shared page) |
| D96 | When the card shows |
| D98 | When the card shows |
| D102 | The large card |
| D1076 | The folded card |
| D1077, D1171 | Entry points and pages |
| D117 | What it does |
| D146 | A place in the code |
| D1111 | A place in the code; The head of the card |
| D1112 | When the card shows |
| D1115 | The head of the card; Facts (a content folder) |
| D1113 | The head of the card; The cards of the picture of a request; A name is never dead |
| D147 | What it does (the labels of the two texts of a crate) |
| D270 | The head of the card |
| D331, D332 | When the card shows |

# Related

- [The interactive page](/spec/12a-interactive-page.md)
- [The map of a level](/spec/12b-page-map.md)
- [The views and the marks](/spec/12c-page-views.md)
- [The tree and the path](/spec/12d-page-tree-path.md)
- [The position and the keys](/spec/12f-page-position-keys.md)
- [The map data](/spec/02c-map-data.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The core: the change](/spec/07c-core-change.md)
- [The committed map: pictures](/spec/09b-committed-map-pictures.md)
- [The committed map: pages](/spec/09c-committed-map-pages.md)
- [The compared point](/spec/13a-compared-point.md)
- [The age of a description](/spec/13b-description-age.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
