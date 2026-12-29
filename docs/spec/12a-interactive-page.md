---
type: Spec
title: "ikarita v0 spec — the interactive page: the file and its areas"
description: "Specifies what the interactive page is as a file, its three modes, the data inside it, its three areas, each control of the bar, the note under the bar, the line of facts, the controls for the size of the picture, the exact sizes and a narrow window."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T01:22:02+09:00" }
---

This file is the first of seven files on the interactive page. It
specifies the page as a file, the data inside it, and the areas of the
page with each control and its exact words and sizes. The other files are:

| File | Subject |
| --- | --- |
| [The map of a level](/spec/12b-page-map.md) | the drawing of a level, the boxes, the lines, the fit and the size of the picture |
| [The views and the marks](/spec/12c-page-views.md) | the three views, each mark, the legend, the contrast |
| [The tree and the path](/spec/12d-page-tree-path.md) | the tree in the aside, the path in the bar |
| [The card](/spec/12e-page-card.md) | the card, the large card, the links to the code |
| [The position and the keys](/spec/12f-page-position-keys.md) | the position in the address, home, the history, the keys, the accessibility |
| [The grounds and the tests](/spec/12g-page-grounds-tests.md) | the colours of ink and paper, the fonts, the look, the automatic check |

This file does not specify the levels, the lines behind a line or the
neighbours (see [The core: levels](/spec/07b-core-levels.md)), the places
(see [The places: boxes and rows](/spec/08a-places-rows.md)), the change
data (see [The core: the change](/spec/07c-core-change.md)), the compared
point and its words (see [The compared point](/spec/13a-compared-point.md)),
or the snapshot, the lock and the share service (see
[Sharing](/spec/14a-sharing.md)).

# What the page is

- `ikarita open` writes the interactive page as one HTML file that
  contains everything: the HTML, the style, the script and the data (D61).
  There is no server process and no account (D61).
- The page loads no file, no font, no image and no script from outside
  the file (D61, D98). It has no outside library (D91). It uses the
  network only after a click on `Share` in the mode `local`, and then
  only to send the locked map to its share service (D192): its content
  policy allows only that address
  ([The grounds, the look and the tests](/spec/12g-page-grounds-tests.md)).
- ikarita draws the page itself: SVG shapes, text and style, with a small
  script. The tool calculates the place of each box and the route of each
  line. The script only shows them and answers the reader (D91).
- The page works when the browser opens it from a `file:` address. It
  works the same from an `http:` or `https:` address (the file way of
  sharing, D82).
- The same source files of the view (the HTML, the style and the
  scripts, without the data) give the view of the share service (D84).
  Each delivery holds only the script files that it can run, so the
  three scripts are not the same (D335). The local page holds the
  code inline. The share service gives it as files at `/v/<v>/`:
  `view.html`, `ground.js`, `view.css` and `view.js`, and `phone.css` and
  `phone.js` for a narrow screen, with no inline
  script and no inline style ([The share service](/spec/14b-share-service.md),
  [The repository of ikarita](/spec/16a-repository.md)). Only the way to
  get the data is different
  ([Sharing: the shared page](/spec/14e-shared-page.md)).
- The script never puts a text of the data into the page as HTML. Each
  text of the data enters the page as a text node or as the value of an
  attribute, through the DOM. The script never uses `innerHTML`,
  `outerHTML`, `insertAdjacentHTML` or `document.write` (D84).
- The script sets a size or a place through the CSSOM
  (`element.style.width = …`), never through a `style` attribute, so
  that the content policy of the share service (`style-src 'self'`, with
  Trusted Types) holds ([Sharing: the shared page](/spec/14e-shared-page.md)).
- The browsers of v0 are the current versions of Chrome, Edge, Firefox
  and Safari on macOS and Linux (D108). The page needs `color-mix()`,
  CSS container queries, `inert`, `:focus-visible` and `localStorage`.

## The order of the file

1. `<!doctype html>`
2. The licence line (D64), exactly one comment line:
   `<!-- ikarita <version> (https://github.com/ikarita-dev/ikarita) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. -->`
   `<version>` is the version of the tool, for example `0.1.0`.
3. `<html lang="en" data-ground="ink">`, then `<head>` with
   `<meta charset="utf-8">`, the content policy (only in the local page:
   `<meta http-equiv="Content-Security-Policy" …>`, see
   [The grounds](/spec/12g-page-grounds-tests.md), "The content policy"),
   only in a page of the mode `local` the share service
   (`<meta name="ikarita-share-service" content="<service>">`, D192),
   `<meta name="viewport" content="width=device-width, initial-scale=1">`,
   `<title>ikarita</title>`, the script of the ground (see
   [The grounds](/spec/12g-page-grounds-tests.md)), then the style. In the
   local page these are one `<script>` block and one `<style>` block. In
   the view of the service they are `<script src="/v/<v>/ground.js">`,
   with no `defer` and no `async`, and
   `<link rel="stylesheet" href="/v/<v>/view.css">`.
4. `<body>` with the bar, the note, the main area (the aside and the
   stage), then the data block (only in the local page), then the main
   script: in the local page the block of the later code
   (`<script type="text/plain" id="later">`, D1142) and one `<script>` block,
   `<script src="/v/<v>/view.js">` in the view of the service.
5. A `<noscript>` element as the first child of `<body>`, with the text
   `This page needs JavaScript to draw the map.`

The script sets `document.title` to `ikarita — <repository>` when the
data is read.

# The three modes

The page has one mode, the value `mode` of the snapshot
([Sharing](/spec/14a-sharing.md)):

| Mode | The page | Start position | The share button | Line of a snapshot |
| --- | --- | --- | --- | --- |
| `local` | of `ikarita open`, in the cache folder of the developer | the address after `#`, else `start` ([The position](/spec/12f-page-position-keys.md)) | `Share`: locks the map, sends it to the share service, copies the link (D192) | none |
| `file` | of `ikarita open --out` (D82) | the same as `local` | `Share position`: copies the complete address of the page | yes, with no stop date |
| `shared` | the view of the share service (D84) | the address only | `Share position`: copies the complete link, with the key | yes |

- The view of the share service always uses the mode `shared`, whatever
  the snapshot says.
- In each mode, a place in the code is a link only through `codeLinks`
  ([The card](/spec/12e-page-card.md)). In the modes `file` and `shared`,
  with no such link, it is text: the path and the line.

# The data inside the page

The data is the **snapshot** of
[Sharing: the snapshot and the link](/spec/14a-sharing.md): one JSON
document, the same for the local page and for a shared page (D84, D89).
In a local page it is in one block:
`<script type="application/json" id="ikarita-data">…</script>`. The script
reads the text of the block and parses it with `JSON.parse`. Only in this
embedding, the tool writes each `<` of the JSON text as `\u003c`, so that
no text of the data can end the block. The bytes of the snapshot (and the
plain text that `share` locks) keep each `<` as it is. A shared page gets
the same document from the share service
([Sharing: the shared page](/spec/14e-shared-page.md)).

The page uses these values of the snapshot:

| Value | What the page does with it | Owner of its shape |
| --- | --- | --- |
| `mode` | the mode of the page (above) | [Sharing](/spec/14a-sharing.md) |
| `repository` | the root of the tree and of the path, the title of level 1, `document.title` | [Sharing](/spec/14a-sharing.md) |
| `commit`, `uncommitted`, `compared` | the line of the compared point; the line of a snapshot | [The compared point](/spec/13a-compared-point.md) |
| `start` | the start position | [The position](/spec/12f-page-position-keys.md) |
| `now` | the parts, their content, `notLookedFor` | [The map data](/spec/02c-map-data.md) |
| `change` | the marks of the change view, the removed parts, the counts | [The core: the change](/spec/07c-core-change.md) |
| `levels`: the places of each level | the boxes, the frame, the lines | [The places: boxes and rows](/spec/08a-places-rows.md) |
| `levels`: the lines of each level, with the direct relation as an index in `now.relations`, and its facts | the lines, the line of facts, the card, the neighbours of a part | [The core: levels](/spec/07b-core-levels.md); [Sharing](/spec/14a-sharing.md) |
| `homeOpen` | home | [The core: levels](/spec/07b-core-levels.md) |
| `ages` | the age of a description on the card | [The age of a description](/spec/13b-description-age.md) |
| `codeLinks` | the links to the code | [The card](/spec/12e-page-card.md) |

The page calculates no place, no route and no change. It calculates only
the impact walk, when the reader selects a part
([The core: the impact](/spec/07d-core-impact.md)), the neighbours of a
part from the lines of its level, with the same walk
([Sharing](/spec/14a-sharing.md), "The neighbours on the page"), and the
counts of the size of the picture.

When the block cannot be parsed, or the snapshot has a version that the
page does not know, a local page shows the page of an error (below) with
the message `The data in this page cannot be read. Run "ikarita open" again.`
When the later code does not start (D1142), the message is
`Part of this page did not start. Load it again.`

## The page of an error

When the page cannot show a map, it keeps the three areas (D103). The
bar keeps only the name "ikarita" and the switch of the ground. The aside
stays, empty. The note is not shown. The message fills the stage: a
heading `The map cannot be opened` (700 18px) and one paragraph with the
message, in `--soft`, centred in the stage, in a column at most 560 px
wide, 60 px from the top of the stage. A shared page uses the same layout
for the messages of [Sharing: the shared page](/spec/14e-shared-page.md),
which owns this layout.

# The three areas

Each page of a map (D180) has the same three areas: the bar at the top, the
aside at the left for the navigation of the page, and the stage for the
content (D103). The page is one column of these, from the top:

| Area | Size | Content |
| --- | --- | --- |
| The bar | 50 px high, full width | the controls below |
| The note | as high as its line, full width; hidden when empty | the line under the bar |
| The main area | the rest of the height | a grid: the aside (256 px wide), then the stage (the rest) |

- The bar: background `--chrome`, a 1 px border `--line` at its bottom,
  padding 0 14 px, the controls in one row, centred in height, with a gap
  of 12 px.
- The aside: background `--chrome`, a 1 px border `--line` at its right,
  padding 10 px 0 16 px, its own vertical scroll. It starts with the label
  `Parts` (700 10.5px, capitals, letter spacing 0.05em, `--quiet`, margin
  2 px 14 px 6 px), then the tree (see
  [The tree and the path](/spec/12d-page-tree-path.md)).
- When the reader hides the tree, the aside is not shown and the stage
  takes the full width.
- The stage: background `--bg` with a grid of dots, no scroll bars
  (D499). Each dot is a circle of the colour `--dot`, 1.1 px in radius
  with a soft edge to 1.5 px. The dots move with the picture: see
  [The map of a level](/spec/12b-page-map.md), "The dot grid". It holds,
  from the bottom layer to the top: the picture (the SVG, full size of the stage), the
  title of the level, the line of facts, the size controls, the card, the
  legend panel. The large card covers each of these.
- `html` and `body` are 100 % high. The page has no scroll of its
  own; only a page in a file has one, in a window under 1024 px.

# The bar

From the left to the right (D103):

| # | Control | Words | Exact look |
| --- | --- | --- | --- |
| 1 | the name | a mark and `ikarita` | the mark: a square 15 × 15 px in `--accent` with a square 7 × 7 px in `--bg` at 4, 4 inside it; the word: 700 22px, letter spacing −0.02em, `--text`; gap 8 px; underline on pointer |
| 2 | the button of the tree | an icon and `Parts` | a tool button (below); the icon: a rectangle 13 × 11 px with a 1.5 px border in the colour of the text, and a vertical line 1.5 px at 3 px from its left side |
| 3 | the path | the names of the open part and its parents | it takes the free width; see [The tree and the path](/spec/12d-page-tree-path.md) |
| 4 | the view tabs | `Structure`, `Change`, `Impact` | one segment (below) |
| 5 | the share of the position | a share icon and `Share position`; `Share` in the mode `local` | a tool button; the icon and the rest: see [The position](/spec/12f-page-position-keys.md) (D168, D192) |
| 6 | the switch of the ground | `ink`, `paper` | one segment, light (below) |

- The name "ikarita" is always at the left end and the switch of the
  ground at the right end (D103). The name is one link to home, with the
  label `ikarita, home` and the tooltip `Home: the start of the map` (D104,
  D109, D147). Its `href` is `#`, and the script handles the click.
- The tooltips (`title`) of the controls: `Parts`: `Show or hide the
  tree of parts`; `Structure`: `What the architecture is now`; `Change`:
  `What changed`; `Impact`: `What a part uses and what uses it`; `Share
  position`: `Share this position: the view, the open part and the
  selected part`; the switch: `The colours of the page`.
- A **tool button**: a 1 px border `--line-bright`, background `--panel`,
  padding 5 px 10 px, 600 13px, `--soft`. Under the pointer: border
  `--quiet`, background `--panel-3`, text `--text`. The button of the tree
  has `aria-pressed`; when the tree shows: background `--panel-3`, border
  `--quiet`, text `--text`.
- A **segment**: one 1 px border `--line-bright` around its buttons,
  background `--panel`. Each button: no border, a 1 px border
  `--line-bright` at its left (not the first), padding 5 px 11 px, 600,
  `--quiet`. Under the pointer: background `--panel-3`, text `--text`. The
  chosen button: background `--accent-fill`, text `--bg`.
- The switch of the ground is a segment with padding 5 px 9 px and weight
  500. Its chosen button: background `--accent-wash`, text
  `--accent-strong`. It does not compete with the view tabs.
- The tip of the copy: a box under the right end of the bar (14 px from
  the right, 56 px from the top of the page), background `--raise`, 1 px
  border `--text`, padding 8 px 12 px, at most 640 px wide, above each
  other layer. Its words are in
  [The position](/spec/12f-page-position-keys.md). It hides after 6
  seconds, or when a new copy shows a new tip.

# The note: the line under the bar

The note is one line under the bar, with the items below in this order.
It is hidden when it has no item. Padding 6 px 16 px, background
`--chrome`, a 1 px border `--line` at its bottom, 12px, `--quiet`, a gap
of 22 px between items. A word in bold is in `--text`. An item does not break
inside: when the items are longer than the line, the next item starts a
second line, 4 px below (for example the line of a snapshot and the
summary of the change view at 1440 px).

| Item | When | Words |
| --- | --- | --- |
| The line of a snapshot | in the modes `file` and `shared` | the words of [Sharing: the shared page](/spec/14e-shared-page.md) (D89); in a box with a 1 px border `--line-bright`, padding 1 px 8 px, `--soft`; its first words in bold |
| The summary of the change view | in the change view | the count of each mark (see [The views](/spec/12c-page-views.md), D99), then the words of the compared point of [The compared point](/spec/13a-compared-point.md) |
| The help of the impact view | in the impact view, no part selected | `Select a part to see what can break if you change it.` |
| The help of a picture with many lines | in the structure view and the change view, when the picture has more than 40 lines ([The map of a level](/spec/12b-page-map.md), D842); also with a selected part, so that the stage does not move | `Select a part to see its lines.` |
| The sentence of the impact view | in the impact view, a part selected | what can break if the reader changes the part (see [The views](/spec/12c-page-views.md), "The sentence of the impact view", D187) |
| A file that cannot be read (D1013) | the map of now could not read a file that says which parts there are; in the change view also when only the map of the compared point could not | `ikarita cannot read <file>:<line>, so its parts are not on the map.`; in the impact view `…, so the map does not know what its parts use.`; in the change view `…, so the map does not know what changed there.`, and for the compared point `ikarita could not read <file>:<line> at <short>, so …`. With more files: `<file>:<line> and 2 more files` |
| The notice of a position | after the page changed a position that it read | see [The position](/spec/12f-page-position-keys.md) |

# The title of the level

**From `0.1.0-alpha.6`** (D257) the title on the stage is gone: the path row of the picture and the head of its frame say where the reader is, and `document.title` is `ikarita — ` and the path, for example `ikarita — shop › crates` ([The folder map: the layout](/spec/20b-folder-pictures.md)).

The word "level" is never shown to a person (D210, D241): not in a text, a
tooltip or a label of the page, and not in the committed map or the
messages of the commands. It stays a word of the code, of this spec and of
the JSON keys.

At level 1, a title lies in the top-left corner of the stage, 9 px from
the top and 12 px from the left, over the picture. It does not move with
the picture and takes no pointer. One line: the name of the repository
(700 14px, `--text`), then `· <n> parts` (12px, `--quiet`), with
a gap of 7 px; padding 4 px 10 px, background `--chrome`, a 1 px border
`--line-bright`. `<n>` is `parts` of the facts of level 1
([The core: levels](/spec/07b-core-levels.md)); `1 part` when it is 1.
Inside an open part there is no title: the box of the open part says
where the reader is, and the path in the bar has the full path.

# The line of facts

One line at the bottom of the stage, over the picture: 32 px high, full
width of the stage, background `--chrome`, a 1 px border `--line` at its
top, 12px, `--quiet`, padding 0 200 px 0 14 px (the right side leaves room
for the size controls). It holds the text, then the button `Legend`.

The text is one line, cut at its end with `…` when it is too long; its
tooltip is the whole text. Its items, joined with ` · `:

1. `<n> parts` (`1 part`): `parts` of the facts of the level.
2. `<n> relations` (`1 relation`): `relations` of the facts.
3. When not 0: `<n> related parts outside` (`1 related part outside`).
4. When not 0, in `--earth`: `<n> of <m> parts have no description`, where `n` is `noDescription` of the facts and `m` is
   `parts` of the facts, the number of item 1 and of the head of the
   frame: each box of the frame, a folder and a data store too (D269;
   this changes D52 for the page). With m = 1:
   `1 of 1 part has no description`.
5. Only on the first picture (level 1), when `notRead` of the map data
   has an item: `not read: <language> <n> files`, each language in the
   order of `notRead`, joined with `, `, for example
   `not read: Astro 1 file, Vue 1 file` (D209, D230). It is before item 4.

The line of facts does not list what the map did not look for (D186):
an entry with a place is on the card of its part
([The card](/spec/12e-page-card.md)), and the general entries are in the
guide of the site.

The counts are those of now ([The core: levels](/spec/07b-core-levels.md)),
in each view.

The button `Legend`: a tool button with padding 2 px 10 px, 12px, and
`aria-expanded`, `aria-controls` = the legend panel. It is always
highlighted, so that a reader finds it (D185): when the panel is closed,
background and border `--accent-fill`, text `--bg` (the look of a chosen
view tab), and under the pointer the border `--text`; when the panel
shows, background `--text`, border `--text`, text `--bg`.
`aria-expanded` says if the panel shows. A click shows or hides
the panel ([The views and the marks](/spec/12c-page-views.md), "The
legend panel").

# The size of the picture

The size controls lie at the bottom right of the stage, 8 px from the
right and 4 px from the bottom, over the line of facts: a button `−`, the
current size as a percentage, a button `+`, a button `Fit`. Each button is
a tool button with padding 1 px 8 px and 12px; the percentage is 500 11px,
at least 40 px wide, centred, `--quiet`. The group has the label
`Size of the picture`. The tooltips: `−`: `Smaller`; `+`: `Larger`;
`Fit`: `Show the complete picture` (D147). The percentage is
round(scale × 100) and `%`. The rules of the size and of the move are in
[The map of a level](/spec/12b-page-map.md). The dots of the stage follow
each size and each move (D499).

# A narrow window

The page of v0 is made for a window of 1280 × 800 px or more. From
D1116 a page with an address has a layout of its own in a window
under 1024 px ([The page on a phone](/spec/12h-page-narrow.md)). The
rest of this section is for a page in a file (`open --out`) and for a page in
a frame, which keep the layout of a computer.

- Such a page has a minimum width of 1024 px (`body { min-width: 1024px }`; D784, before it 1040).
  In a narrower window the browser scrolls the page of `open --out` sideways, and
  each control still works.
- At 1280 × 800 the small card can cover parts of the picture, and the
  line of facts is cut with `…`; its tooltip gives the whole text.

The page of v0 has no search in the tree, no mark "may be affected" in
the tree and no font file inside it: these
are after v0 (D107, [After v0](/spec/17-after-v0.md)). The size and the
speed of the page are in [The tests](/spec/12g-page-grounds-tests.md).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D46, D186 | The line of facts |
| D52 | The line of facts |
| D1013 | The note: the line under the bar |
| D61 | What the page is |
| D64 | The order of the file |
| D82 | What the page is; The three modes |
| D84 | What the page is; The three modes |
| D89 | The note |
| D91 | What the page is; The data inside the page |
| D98 | What the page is |
| D99 | The note |
| D103 | The page of an error; The three areas; The bar |
| D104, D109 | The bar (the name "ikarita") |
| D107 | A narrow window |
| D108 | What the page is |
| D147 | The bar (the tooltip of the name); The size of the picture |
| D168 | The three modes; The bar (`Share position`) |
| D192 | What the page is (the network after a click); The order of the file; The three modes; The bar (`Share`) |
| D185 | The line of facts (the button `Legend`) |
| D187 | The note |
| D1142 | The order of the file (the later code) |
| D499 | The three areas (the dots of the stage); The size of the picture |

# Related

- [The map of a level](/spec/12b-page-map.md)
- [The views and the marks](/spec/12c-page-views.md)
- [The tree and the path](/spec/12d-page-tree-path.md)
- [The card](/spec/12e-page-card.md)
- [The position and the keys](/spec/12f-page-position-keys.md)
- [The grounds and the tests](/spec/12g-page-grounds-tests.md)
- [The core: the map data](/spec/07a-core-map.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The core: the change](/spec/07c-core-change.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The compared point](/spec/13a-compared-point.md)
- [The age of a description](/spec/13b-description-age.md)
- [The core: the impact](/spec/07d-core-impact.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [The share service](/spec/14b-share-service.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [After v0](/spec/17-after-v0.md)
