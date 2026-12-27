---
type: Spec
title: "ikarita spec — the folder map: the layout, the lines and the page"
description: "The layout of each picture of 0.1.0-alpha.6 with the boxes of the path at the top, the frame and its head, the grey line contains, the fit in the window, the routes of the lines and how the tests prove that no line passes behind a box, the folder box, its marks, its card and its row in the tree, the legend, the screen reader and the keyboard, the size of the script, and what waits for a later release. The second of two files on the folder map."
tags: [ikarita, spec, alpha-6]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T04:01:00+09:00" }
---

This file is the second of two files on the folder map of `0.1.0-alpha.6`.
[The folder map: folders, relations and positions](/spec/20a-folder-map.md)
(`20a`) says which folders are boxes, which boxes and lines each picture
has, and the data. This file says where the core puts them, how the lines
go, and what the page draws. Each rule that the owner did not decide is
proposed by the lead while the owner was away; the owner has not confirmed
it (D257 to D259).

# The layout of each picture

Each picture, the first picture, a folder, an App and a part inside an
App, has the same form (D257). From the top:

1. **The path row**: the boxes of the path, from the repository to the
   open folder or part, joined by the grey line "contains".
2. The rows of the band `uses-level`: the related parts outside that use
   the picture (D92).
3. **The frame** around the parts of the picture, with its **head** in its
   top-left corner. Inside: the rows of the band `code`, the rows of the
   band `store` and the removed rows (08a).
4. The rows of the band `used-by-level`: the related parts outside that
   the picture uses (D92).

The first picture has the frame too: it holds the parts of the
repository, and its path row has one box, the repository. One form for
each picture is simpler to read and to build than a special first
picture. The prototype that the owner accepted drew the first picture with
no frame and a grey line from the repository to each box; with 15 boxes
these grey lines would cross the green lines.

This changes D95: the box of the open part is no longer at the top left
of the frame with its full content. The path row and the head say where
the reader is, and the card of the open part has its content.

## The path row

- It is the first row, row 0. Its boxes are, from the left: the
  repository, then each folder and part of the chain from the first
  picture down to the open one (the holder chain of `20a`, then the
  parents of 07b). On the first picture it has one box. The App in the
  root folder whose picture is the one of the repository is no box of its
  own: the box of the repository stands for it (07b, D1085). Each other App
  has its own box; when its label is the name of the repository (D427), the
  text is its kind word and its label (`Rails app shop`, D436).
- A **path box** is 34 points high. Its text is one line, 600 13px: the
  name of the repository, the label of a folder with its final `/`
  (`crates/`), as the head, the tree and the path of the bar write it
  (D267), or the label of a part. Its width is 24 + 7.8 × n points,
  where n is the number of characters of the text, at most 60 (the name of a Go module is an address); at least
  72. A longer text is cut with `…` in the page; its title has the whole
  text. A character of the monospace font at 13px is 7.8 points; the core
  uses the number of characters, not a font, so the width is the same on
  each computer (D92).
- The boxes are 34 points apart. Between two of them, a horizontal grey
  line at half their height: `contains`.
- The row is centred, as each row (08a). Its need is the width of its
  boxes and spaces. No line crosses the path row, because no line goes to
  a path box and the rows of the band `uses-level` are below it.

## The frame and its head

- The **head** takes the place of the box of the open part of 08a: the
  same row (the row of the open part), at x of the frame + 14 and y of the
  frame + 14, with each rule of 08a and 08b for that box (the need of its
  row, the extra space above it, a line passes it on its right only).
  The space between the head and a row of the band `code` or `store`
  under it is 26 points, not 54: the text of the head ends about 20
  points below its top, so the space under the text is the 34 points
  between two boxes of a row (D265). Under a removed row or an outside
  row it stays 54, because the bottom of now of the frame passes there.
- The head is 28 points high. Its text, 600 12px: on the first picture
  `<repository> · <n> parts`; on a folder `<label> · <n> inside`
  (`crates/ · 4 inside`); on an App or a part
  `<kind word> <label> · <n> inside`, with no label when the last word of
  the kind word is the label in any case (`Rails models · 19 inside`,
  D430). n is the number of boxes of the bands
  `code` and `store` of the picture (`1 part`). Its width is 20 + 7.2 × n
  points with n the characters of the text, at most 40 (then cut with `…`).
- The frame has the rules of 08a "The frame and the box of the open part",
  with the head in place of that box; its least width is
  14 + the width of the head + 80 + 40.
- The frame is a soft panel with round corners of 14 points and the fill
  `--frame-fill`; the dots of the stage show through it (D499, 12b).
- The output of the places has `head { x, y, width, height, text }` in
  place of `openPart`, and `path: [{ name, x, y, width }]`; `name` is null
  for the repository.
- The last path box of a picture with an open part is 18 points wider:
  the room of the sign of its mark. The page draws the text of the head
  at 11.5 px and the text of a path box at 12.5 px, so that the text
  fits the widths above in each browser (D260).

## The grey line "contains"

- From the last path box to the head, the core routes one more line with
  the rules of 08b: U is the last path box, L the head, so it passes the
  rows of the band `uses-level` in their spaces and crosses the top of the
  frame at a gate. It has one port on each side, in the middle.
- It is in the output as `contains: { path }`. The page draws it 1 point,
  `--line-bright`, with no arrow head and no pointer. It is not a relation:
  it is never marked, never in a count, and the impact walk ignores it.

## The fit in the window

The map fills almost the whole window (D210). 12b "The fit" changes:

- The title of level 1 (D241) is no longer on the stage: the path row and
  the head say the same. So ah = ch − f − 8, and the `viewBox` has
  y = −max(0, ah / k − H) × 0.35.
- fit(a) = min(a / W, ah / H, 1.5): a small picture can be larger than
  today (1.2), as in the prototype.
- `document.title` is `ikarita — ` and the texts of the path boxes joined
  with ` › `: `ikarita — shop › crates/`.

The fit of four pictures, measured in the page after D265 (the stage is
the window less the bar of 50 px, the aside of 256 px, the line of facts
and 8 px; with no note):

| Picture | Rows of the frame | 1280 × 800 | 1440 × 900 | 1920 × 1080 |
| --- | --- | --- | --- | --- |
| ikarita, first picture: 5 boxes | 3, 1, 1 | 108 % | 124 % | 150 % |
| `example-fleet`, first picture: `crates/`, `tools/`, 5 data stores | 2, 3, 2 (was 2, 5 at 90 %) | 108 % | 124 % | 150 % |
| ikarita, `crates/`: 11 parts, 3 outside | 4, 4, 3 (was 6, 2, 3 at 76 %) | 89 % | 102 % | 126 % |
| `example-fleet`, `crates/`: 24 parts, 140 lines | 6, 1, 6, 4, 5, 2 | 49 % | 56 % | 69 % |

The rows do not depend on the window (D92, D244). A picture of the page
with 40 boxes or fewer has the rows that show it largest in a fixed stage
of 1200 × 800 points, a window of 1440 × 900 (D265): the core places the
rows of now with a limit of 6, then with each limit from 7 to 12 and from
5 down to 1, and keeps the first limit whose fit, min(1200 / W, 800 / H,
1.5), is more than 5 % larger than the best one before it. Rows of 6
stay when no other limit is clearly better. A larger picture has the
rows of D244, for a window of 3 to 2. The committed map keeps the rows
of 08a (09b), so its files do not change. With rows of 6, the frame of
`crates/` of ikarita (11 parts, 3 outside parts) was twice as wide as
high and showed at 76 % in 1440 × 900; with rows of 4 it shows at
102 %. The picture of `crates/` of `example-fleet` (24 parts in 7 rows of
ranks, 140 lines) stays at about 56 %: its ranks set its height, and
wider rows do not make it lower.

An outside box is as wide as its label needs: 36 + 7.8 × n points for a
label of n characters, n at most 30, and at least 172 (D266). The label
has the chip `outside` after it on line 2, and the kind word has line 1
alone (D435): the box is at least 36 + 74 + 7.8 × n points for the label
with the chip, and 36 + 20 + 7.6 × m points for a kind word of m
characters after the sign of a service, so that no word is cut. The 36 is
the text space of an outside service in its slanted shape (17 on each
side) and 2 to spare. The picture of the page has the labels of its
outside boxes; the committed map has no places. A folder of a website with 79 or 150 files is a
picture of an App (`19b`), not a folder box, and keeps D244: it shows at
about 34 % and the reader makes it larger.

The outside parts stay in rows above and below the frame (D92). The
prototype put them at the right of the frame, which uses the width of a
wide window better, but needs routes that turn around the frame; that is
a later step, after the property test of the lines is in place.

# The lines

## The geometry

The routes of 08b already are Bezier curves (D212): between two points of
a route, a cubic curve `C x0 (y0 + dy) x1 (y1 − dy) x1 y1` with
dy = (y1 − y0) × 0.5, vertical at both ends, as in the prototype; a
straight vertical piece only where the line passes a row in a space
between two boxes, so the curve and the straight piece join with no
corner. A line to the next box in one row is a short straight line, and a
line to a further box in one row is a low arc. `0.1.0-alpha.6` keeps this
geometry (D258). The arrow head stays 7.5 points long and 8.4 wide, its
tip on the side of the used box.

## Why no line passes behind a box

By construction (D258):

1. Each row has one height, so the boxes of a row are in the band of y of
   that row, and the space between two rows has no box.
2. A curve of a route goes from a point 8 below a row (or a side of a box)
   to a point 8 above the next row. Its y never leaves this interval,
   because its two control points have y between its two ends. So a curve
   is always in a space between two rows.
3. Where a route crosses a row, it is a vertical straight piece at a pass:
   in a space between two boxes (17 from each, and the spread of the lines
   of one space is at most ± 12), or free, more than 12 outside the first
   or the last box of the row, or at the right of the head.
4. A line to the next box is between two boxes of one row. An arc rises at
   most 43 above its row, and the space above a row is at least 54.
5. The path row has no line, the head and the path boxes are boxes for
   the rules 1 to 4, and the line "contains" follows the same rules.

## The tests

- **Check 3 of 08b** stays the exact test: each piece of each path is
  clipped against each box, the path boxes and the head included, with no
  sample. It now also checks the line "contains".
- **A property test over all examples**: each picture of each example
  repository (the folder pictures included), with and without its compared
  map, gives no problem of the checks of 08b.
- **A property test over generated pictures**: 500 pictures from a fixed
  seed, with a small generator in the test (xorshift, no new library):
  1 to 160 boxes, 0 to 3 lines for each box, each band, with and without an
  open part, with removed boxes and lines. A failure is a fault of the
  routes, not of the test: the build fixes the routes and keeps the seed of
  the failure as a fixed case.

## Many lines to one box

The ports of a side spread over its middle 76 % (08b), one port for each
line, so 20 lines on one side are 7.8 points apart on a box of 204. The
prototype joined the long lines to one box into one trunk. This is not in
`0.1.0-alpha.6` (D258): a trunk hides from which box a line comes, the
exact test of a route becomes a test of a tree of routes, and the pictures
of the examples are readable without it.

## The time of a large picture

A picture of 150 boxes and 300 lines must have its places in less than 50
ms in the core, and the page must draw it in less than 100 ms from the
click (12g). Measured on `0.1.0-alpha.5` (macOS, Apple silicon, release
build): `ikarita open --out` of an App with 150 files and 300 imports takes
0.08 s, 0.01 s more than `ikarita map`, so the places of that level take
about 10 ms; the page draws it in 7.5 ms in Chromium, 29 ms in Firefox and
16 ms in WebKit (ticket 23).

# The page

## The folder box

On the first picture of a repository with several Apps, a folder is a frame
around them, and not this box ([33j](/spec/33j-repository-picture.md)).

A folder box is a box of the band `code`, 204 × 96 points, with the look
of 12b "The box of a part" and these differences (D255):

- **Shape:** a rectangle with corners of 2.5, and an extra line that draws
  a tab at its top left: `M0 10H(0.36w)L(0.36w + 10) 0`. The tab is inside
  the rectangle, so a line still meets the top side at its port. The text
  has 17 px of padding at the top.
- **Line 1:** the sign of a folder (11 × 11 px, the outline of the folder
  of the tree, 1.2 px `--quiet`), then the word `folder` in the style of a
  kind word. Never a colour only (D99): the shape, the sign and the word
  each say "folder".
- **Line 2:** the label, `crates/`.
- **Line 3:** the labels of its items, in byte order, joined with `, `:
  `ikarita-core, ikarita-exec, ikarita-git, …`, two lines at most, cut with
  `…`. A folder has no description: no reader gives one, and the map never
  invents a text (D52). A text from a `README.md` of the folder can come
  later: it needs a reader of that file and a rule for a README that
  starts with a title or badges.
- **Line 4:** `<n> inside ›` (D211), with n the number of its items. No
  badges.
- In the change view, when the box has a mark, line 3 starts with the
  inside counts of `20a`: `+1 new · ~2 changed · −1 removed`, each count
  with its sign and its colour, only the counts that are not 0, then the
  labels on the rest of the two lines. So a change inside a closed folder
  is never only a colour on its border.
- The SVG title is `folder crates/`. The aria label is
  `folder crates/, 4 inside`, then the word of its mark.

## The path box and the head on the page

- The last path box is the box of the open part: a click selects the open
  part (its card), as the box of the open part today. It takes the mark of
  the open part in the change view and the impact view: its border and
  its wash, and the sign of the mark before its text (`~ crates`); the
  frame takes the colour and the pattern of that mark (12b).
- Each other path box goes to its picture with a click, as the item of the
  path in the bar (12d). Under the pointer: border `--soft`. These boxes
  are not Tab stops and are hidden from a screen reader: the path in the
  bar has the same actions and the same names (D94).
- A path box: fill `--panel`, border 1 point `--line-bright`; the last one
  border `--text`, 1.5 points. The head: no border, text `--soft`, the
  count in `--quiet`; it takes no pointer.

## The card of a folder

The card (12e) of a selected folder box has:

1. The head: the sign and the word `folder`, the label `crates/`; the
   buttons `Open · 4 parts inside` and `Close`.
2. `Inside`, with the count: one row for each item, as a link (kind word
   and label, or `folder` and label), by label; a click shows that item.
   Then `<n> relations between the parts inside.` when n is not 0.
3. `Entry points and pages`: the items of each part that it holds, at each
   depth, with the rules of 12e.
4. `Uses` and `Used by`: the neighbours of its box on its picture (`20a`).
5. `Code`: the path of the folder, `crates/`, as a place in the code with
   the rules of 12e (GitHub shows a folder at a `blob` address), then
   `Name: ` and `dir:crates` in the code style.

It has no "What it does" and no "Not looked for here".

## The tree

The list keeps its rows ([12d](/spec/12d-page-tree-path.md), D750). A folder row whose folder is a folder box
(the same name `dir:<path>`) acts as the row of a part: a click shows the
folder (the picture of its holder, the folder selected), a double click
and Enter open it, it takes the looks "open", "selected" and "under the
pointer", and the pointer on it marks the box. Its chevron still opens or
closes the row. Each other folder row keeps the rules of D167. The marks of
a folder row in the change view and the impact view do not change (12c).

## The legend

The legend of each view (12c) changes:

| Entry | Sample | Words |
| --- | --- | --- |
| the frame (replaces the entry of the open part) | the frame with its head | `The frame holds the parts of this picture. The boxes above it are the path: each one contains the next.` |
| the grey line | a grey line with no arrow | `contains` |
| a folder, when the picture has one | the shape of a folder | `A folder of the repository. N inside › opens it.` |
| an outside box | as today | `A related part outside this picture.` |

## The screen reader and the keyboard

- The Tab order: the bar; the tree; the last path box (the open part);
  the boxes, row by row from the left; `Legend`; the size controls; the
  legend panel; the card.
- A folder box is `role="button"` with `tabindex="0"`; Enter and Space
  select it. Its card has `Open`. Enter in the tree on its row opens it.
- The live region says after a new picture: `<repository>, <n> parts` on
  the first picture, `folder crates/, <n> parts inside` on a folder, and
  as today on a part.
- Escape goes to the picture that holds the open one (`20a`); the focus
  goes to the box of the folder or the part that was open.
- Colour is never alone (D99): a folder has a shape, a sign and a word; a
  mark has a word and a sign; the line "contains" is grey, has no arrow
  head, and has its entry in the legend.

## The size of the script

The style and the script of `0.1.0-alpha.5` are 168 208 bytes: 1 792
bytes under the limit of 170 000 (D195). The build of `0.1.0-alpha.6`
needs 175 525 bytes, so the limit is 176 000 (D262); after the fixes of
D265 to D269 it is 175 786 bytes. The new code (the path row, the
head, the line "contains", the folder box, its card, its row in the tree,
the legend) replaces code that goes (the box of the open part with its
content, the title of level 1). The build measures the size after each
slice. When the page cannot stay under the limit, the build stops and the
lead decides between a cut and a new limit (D259); the code that runs at
the first picture must stay under its 300 ms (12g).

# What waits

`0.1.0-alpha.6` is the folder map only (D213, D259). These wait:

- folders in the committed map, and its README with folders (`20a`);
- the description of a folder from its `README.md`;
- labels on lines (`serves its files`);
- the outside parts at the right of the frame, and trunks of lines;
- folders inside a Go module (D31 keeps a flat list);
- the helpers line of D203 for Rust and Go (below).

## The helpers line of D203 for Rust and Go (a proposal for later)

A crate or a Go module whose folder is in a folder named `scripts` (at any
depth), and that no other App uses, is a one-time helper: it is not a
box, and the quiet line of D232 names it on the first picture:
`Not on the map: 1 helper (scripts/pg-to-d1).` The rule uses only a fixed
name and the relations, as D223 for JavaScript. A crate `xtask` is a tool
of the repository too, but it is a box in many maps today, also in
ikarita: to remove it is a change of the committed map of each such user,
so it needs the owner. This is for a later release, not `0.1.0-alpha.6`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D52 | The folder box (no invented description) |
| D91, D92 | The layout of each picture; The path row |
| D429, D430 | The path row; The frame and its head |
| D94 | The path box and the head on the page |
| D95 | The layout of each picture (changed by D257) |
| D99 | The folder box; The screen reader and the keyboard |
| D195 | The size of the script |
| D203, D232 | The helpers line of D203 |
| D210 to D212 | The layout; The fit; The lines |
| D244 | The fit in the window |
| D255, D257 to D259 | The folder box; The layout; The lines; What waits |
| D499 | The frame and its head (the soft panel) |

# Related

- [The folder map: folders, relations and positions](/spec/20a-folder-map.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The places: lines](/spec/08b-places-lines.md)
- [The interactive page: the map of a level](/spec/12b-page-map.md)
- [The interactive page: the views and the marks](/spec/12c-page-views.md)
- [The interactive page: the tree and the path](/spec/12d-page-tree-path.md)
- [The interactive page: the card](/spec/12e-page-card.md)
- [The interactive page: the position and the keys](/spec/12f-page-position-keys.md)
- [The folder map (build ticket)](/build/tickets/24-folder-map.md)
