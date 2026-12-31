---
type: Spec
title: "ikarita v0 spec — the interactive page: the map of a level"
description: "Specifies how the page draws one level from its places: the SVG structure, the box of a part line by line, the shape of each role, the box of the open part and the frame, the outside box, the line and its arrow head, the pointer and the click, and the fit, the size and the move of the picture."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T11:57:49+09:00" }
---

This file specifies how the interactive page draws one level. The page
draws the places that the tool calculated
([The places: boxes and rows](/spec/08a-places-rows.md) and
[The places: lines](/spec/08b-places-lines.md)); it calculates no place
and no route (D91). It also specifies the fit, the size and the move of
the picture in the stage.

The marks of the change view and of the impact view, and the look of a
line in these views, are in [The views and the marks](/spec/12c-page-views.md).
The colour tokens (`--box`, `--accent`, …) are in
[The grounds](/spec/12g-page-grounds-tests.md). A size in "px" is a CSS
pixel; a size in points is a point of the SVG picture, which the page
scales.

# The SVG

The picture is one `<svg>` element that fills the stage, with the role
`group` and the label `Map`. Its `viewBox` is the part of the picture that
the stage shows (see "The fit, the size and the move"). It has two
groups, in this order:

1. `lines`: one group for each line of the level that the view shows.
2. `boxes`: one group for each box that the view shows, and the group of
   the box of the open part. The groups are in order of y, then x, so
   that the Tab key goes through the boxes row by row, from the left.

The class of the `<svg>` names the view (`view-structure`, `view-change`,
`view-impact`), and the impact view with a selected part adds `has-focus`.

The snapshot has the picture of each view ([14a](/spec/14a-sharing.md), "The
levels"): the boxes and lines that only the change view shows are only in
its picture (see [The views](/spec/12c-page-views.md)).

# The picture of a request and the quiet boxes

The picture of an App with a request (33a) and the quiet boxes (D759) use the
same `<svg>`, with two more groups: `frames` below `lines`, and `words` between
`lines` and `boxes`.

- **An open folder** is a frame with the folder icon, the name with `/` and the
  button `N inside ›`. A click on it selects the folder.
- **A large box** is the box of a part (below) with the name of the folder and
  the line of facts in place of the description. The card has the
  description.
- **A small box** has one line: the icon, the name, and a few words at its
  right (`4 files`).
- **A row** is the icon, the name and its note. `+N more` opens the folder.
- **A quiet box** has no fill and two lines: the icon and the name, then the
  reason of its row in `--quiet`. In the change view it has the mark of its
  row; the counts of the summary line are only of parts.
- **A word** is 12 px in `--soft`, beside its line. The line of the request
  comes from the left side with the word `request`.
- **A quiet line** has no display until one of its ends is selected or, in
  the change view and the impact view, the line has a mark. Its drawing is not
  in the page before something can show it: a selection, a box under the
  pointer, a way, or one of these two views. So the first picture of a large
  repository comes faster. A line with an
  empty `path` is not in the drawing (D1016).
- The small texts of this picture are larger than in the other pictures: 10.5
  to 12 points, because its picture is larger and shows smaller.

# The box of a part

A box is a group `<g>` with `transform="translate(x y)"` of its
`BoxPlace`. Its size is the `width` and `height` of its place: 204 × 96
points for a part of the level, 172 × 54 for an outside part. Inside the
group, in this order:

1. The shape of its role (below), filled `--box`, with a 1 point border
   `--box-line`.
2. The extra line of the shape, when it has one, with no fill and
   the same border.
3. A `foreignObject` at (0, 0), of the size of the box. It holds the text
   of the box (below), built with DOM calls, with the words of its marks
   (see [The views](/spec/12c-page-views.md)): nothing of a box is outside
   its shape, so nothing of a box covers a line (see "Where a line meets a
   box").
4. An SVG `<title>`: the kind word and the label, for example
   `crate shop-api`; for an outside service and a job, then `, outside service` or
   `, job`.

## The text of a box of the level

The text area is exactly the size of the box, with a padding of 8 px at
the top, 11 px at the sides and 6 px at the bottom; 17 px at the top for a
data store (below the rim of its shape); 17 px at both sides for an outside
service and at the right side for a job (inside the shape). The font is the monospace font
of the page, 11px with a line height of 1.3, `--text`. Nothing goes out of
the box: each line has its rule for a long text.

| Line | Content | Look | Long text |
| --- | --- | --- | --- |
| 1 | the word of the mark when the box has one ([The views](/spec/12c-page-views.md)), the kind word, then one chip for each output that the kind word does not say (D242) | 14 px high; gap 6 px. The kind word: 600 9.5px, capitals, letter spacing 0.03em, `--quiet` (`--soft` on a box with a mark). An output chip: 600 10px, line height 12px, padding 0 5px, 1 px border `--line-bright`, `--soft`, not in capitals | the kind word and a chip show only when they fit whole: none is cut (D677) |
| 2 | the label | 600 13.5px, line height 1.4, letter spacing −0.02em, margin 1 px at the top | one line; a label whose characters × 8.4 px are more than the room of the box (its width − 22) has two lines, and the description then has one line (D432). A line breaks only after `_`, `-`, `/` or a space, or before the last `.`; the first line takes as many pieces as fit; a line that still does not fit ends with `…` (D450) |
| 3 | the description (a code part) or the facts (a data store) | 11px, line height 1.3, `--soft`, margin 1 px at the top | two lines at most, cut with `…` at the end of the second; a word longer than a line breaks |
| 4 | the badges, then the count of the parts inside | at the bottom of the box, 17 px high; only for a code part | a badge shows only when it fits whole, and the count always: none is cut (D677) |

- The kind word is `word` of the part in the map data (D204, D214). An outside
  service and a job have the **sign of the role** before it (below). The kind
  words of today and the output words are those of
  [The parts](/spec/02a-parts.md): `crate`, `module`, `Go module`,
  `Go package`, `D1 database`, `R2 bucket`, `KV namespace`, `queue`,
  `Durable Object`; `library`, `binary`, `Worker`, `desktop app`.
- **No double word (D242).** An output has no chip when the kind word
  contains its word, in any case: `Vite website` with `website`, `Worker`,
  `library`. `binary` has no chip either when the kind word contains
  `program`. `Next.js app` keeps the chip `website`, and `crate` each of
  its chips. The card has the same rule, and so has the committed map
  ([09b](/spec/09b-committed-map-pictures.md), D249). The map data keeps
  each output.
- Line 3 of a code part is `summary` of its description
  ([The content of a part](/spec/02b-part-content.md)): for a crate, the
  `description` of `Cargo.toml` when it has one, else the first sentence
  of the doc comment (D52, D117). A text between two backticks is shown in
  the code style (0.95em, background `--code-bg`, padding 0 3 px), without
  the backticks. A part with a null description shows
  `no description yet` in italic, `--earth` (D52).
- Line 3 of a part that is not code, for example a data store, is its facts, in the order of
  [The parts](/spec/02a-parts.md), each as `<word> <value>` with the value
  in the code style, joined with ` · `; for example
  `binding DB · database name shop-production`. A data store has no line 4
  (D52).
- Line 4 starts with one badge for each interface type of its entry
  points, in the order of [The content of a part](/spec/02b-part-content.md)
  (`REST`, `MCP`, `UTCP`, `CLI`, `Worker`, `Desktop`), then the badge
  `Page` when the part has pages (D33, D111). A badge that line 1
  already says, as the kind word or a chip, is left out: a `Worker` with
  an entry point of the type `Worker` has the chip and no badge (D242,
  D268). A badge: 700 9px, line
  height 13 px, letter spacing 0.02em, padding 0 4 px, 1 px border
  `--line-bright`, `--soft`, 4 px apart.
- At the right end of line 4, a part with parts inside has the button
  `<n> inside ›`, where n is the number of `parts` of its level
  ([The core: levels](/spec/07b-core-levels.md)). The button: 600 10px,
  line height 15 px, padding 0 5 px 0 7 px, 1 px border `--line-bright`,
  background `--box`, text `--accent-fill` (the green `#22c55e` in ink,
  `--accent-strong` in paper, D211), at least 4.5 to 1 in each view; the
  sign `›` is 13px. Under the pointer:
  background `--text`, border `--text`, text `--bg`. Its tooltip is
  `Open: show the parts inside`. A click opens the part; it does not
  select the box. It is not a stop of Tab ([The position and the
  keys](/spec/12f-page-position-keys.md)).
- **A click goes through a folder that is alone (D243).** When the only box
  of the bands `code` and `store` that the view shows inside a part is a
  folder (its word is `folder`), the click opens the content of that folder,
  and so on down to the first part with more. A double click, the button
  `Open` of the card, and Enter or a double click in the tree do the same.
  The position, the tree and the path name the part that shows, with each
  step in the path; `n` stays the number of parts directly inside. Escape:
  see [The position and the keys](/spec/12f-page-position-keys.md).
- A part of now can have a level only because of the map of the compared
  point: each part inside it is removed. In the structure view and the
  impact view, n counts only the parts of now inside it; with n = 0 the
  box has no button and no count, and a double click does nothing. In the
  change view the box has the button, and n is the number of boxes of the
  bands `code` and `store` that the change view shows on that level.

**A folder of files.** The box of a content folder and of a static folder
shows its fact `files`, with at most 2 groups and then the rest as
`other` ([28a](/spec/28a-content-and-static-folders.md), D503). A static folder never
shows "no description yet", and the line of facts leaves the
folder out of both numbers of "N of M parts".

## The shape of each role

The shape says the role of the part (D29, D98, D204). An app and a part inside an
app have a second form (`form` is `cut`, D215). It is a path in the coordinates
of the box, in points, with w and h the size of the box. A shape is a symbol of the
role, so it keeps its round or cut corners; the square corners of D98 are
for the bars, the buttons, the tree and the card.

| Role, form (today) | Shape | Path | Extra line |
| --- | --- | --- | --- |
| app, `plain` (crate) | rectangle with round corners, radius 11 | a rounded rectangle 0, 0, w, h, r = 11 | none |
| inside, `plain` (module) | rectangle with small round corners, radius 2.5 | a rounded rectangle, r = 2.5 | none |
| app, `cut` (Go module) | octagon: each corner cut by 12 | `M12 0H(w−12)L(w) 12V(h−12)L(w−12) (h)H12L0 (h−12)V12Z` | none |
| inside, `cut` (Go package) | rectangle with a folded top-right corner of 15 | `M0 0H(w−15)L(w) 15V(h)H0Z` | `M(w−15) 0V15H(w)` |
| data (each data store) | cylinder; r = 8, or 5 when h < 70 | `M0 rA(w/2) r 0 0 1 (w) rV(h−r)A(w/2) r 0 0 1 0 (h−r)Z` | `M0 rA(w/2) r 0 0 0 (w) r` |

The five kinds of data store share the cylinder; the kind word tells
them apart. An outside service is a box that leans by 12:
`M12 0H(w)L(w−12) (h)H0Z`. A job is a box with a point at its right side:
`M0 0H(w−12)L(w) (h/2)L(w−12) (h)H0Z` (D216). A rounded rectangle with radius r is
`M r 0 H(w−r) A r r 0 0 1 w r V(h−r) A r r 0 0 1 (w−r) h H r A r r 0 0 1 0 (h−r) V r A r r 0 0 1 r 0 Z`.

## The sign of a role

The word of an outside service or of a job does not always say its role. So
the two roles have a sign of 11 × 11 px before the kind word, on the box and on
the card: lines of 1.2 px in `--quiet`, not filled (D216). An outside service
has a square that an arrow leaves at the top right; a job has a clock. The
sign has the name `outside service` or `job` for a screen reader, and the
legend explains it ([The views](/spec/12c-page-views.md)).

## The box of an outside part

An outside part (band `uses-level` or `used-by-level`) is a related part
outside the open part (D95). Its box is 172 × 54 points, filled
`--box-out`, with a 1 point border `--line-bright`. Its text has a padding
of 11 px at the top (13 px for a data store), 10 px at the sides and 6 px
at the bottom (with the word `description not updated`: see
[The views](/spec/12c-page-views.md)), and two lines only: line 1 with the kind word and the chip
`outside` (a 1 px dashed border `--faint`, `--quiet`, weight 500; no
output chip; a kind word that is too long for its room is cut with `…`, so the
chip shows whole: the room is 91 px, 67 px for a job and 60 px for an
outside service, and a character of the monospace font is 6.2 px; each
other word keeps its layout), and line 2 with the label in 12.5px. It has no description,
no badges and no count.

# The box of the open part and the frame

**From `0.1.0-alpha.6`** (D257) this section is replaced by [The folder map: the layout](/spec/20b-folder-pictures.md): the open part is the last path box at the top, and the frame has a small head in place of the box of the open part. The folder box and its shape are in the same file (D255).

When a part is open, `openPart` of the places gives its box, at the top
left of the frame (D95). The page draws it as a box of the level above:
the same size, shape and text (D95), with two differences:

- At the right end of line 4, the text `<n> parts` (`1 part`) in place of
  the button: n is the number of boxes of the band `code` or `store` that
  the view shows. It has no border and is not a button.
- Its group holds the frame first: a rectangle at the `x`, `y` and
  `width` of `frame`, with no fill and a 1 point border `--line-bright`,
  that takes no pointer. **From D499** the frame is a soft panel: its
  fill is `--frame-fill`, a light colour with a low alpha that lets the
  dots of the stage show through, and its corners are round with a radius
  of 14 points (the attribute `rx`). Its height is `frame.heightNow` in the structure
  view and in the impact view, and `frame.height` in the change view
  ([The places: boxes and rows](/spec/08a-places-rows.md)).
- When the box of the open part is under the pointer or has the focus,
  the frame takes `--soft`. When the box has a mark, the frame takes the
  colour and the pattern of that mark. When it is selected, the frame
  takes `--text`, 1.5 points.

The aria label of this box ends with `, open, <n> parts inside`. A double
click on it does nothing.

# The look of a box

| Look | Border of the shape | Fill |
| --- | --- | --- |
| at rest | `--box-line`, 1 point (`--line-bright` for an outside box) | `--box` (`--box-out`) |
| under the pointer, or with the focus of the keyboard | `--soft`, 1.6 points | no change |
| with a mark | see [The views](/spec/12c-page-views.md) | see there |
| selected | `--text`, 2.4 points; this wins over each other look | no change |

The extra line of a shape takes the colour of the border.

# The line

A line is a group with, in this order: an SVG `<title>`; a hit path (the
same path, no fill, a transparent stroke 9 points wide, which takes the
pointer on its stroke); the visible path (`path` of its `LinePlace`, no
fill); the arrow head.

- A line at rest: the accent colour of the ground (`--accent`), 1 point
  wide, at the strength 0.55 (the opacity of the group; the token
  `--rest`) on both grounds (D93, D115).
- An exact relation is a solid line. An approximate relation is a dashed
  line: `stroke-dasharray: 5 4` (D48). `exact` comes from the line of the
  level ([The core: levels](/spec/07b-core-levels.md)).
- The lines of the part under the pointer (on the map or in the tree):
  `--accent`, 2 points wide, strength 1 (D93, D115).
- The lines of the selected part, in the structure view and in the change
  view: `--accent`, 2.8 points wide, strength 1 (D93, D115).
- A picture with many lines has faint lines at rest (below).
- A line with one of these looks is drawn after the other lines, so it is
  above them. The boxes are always above the lines.
- The arrow head is a filled triangle in the colour of the line, with its
  tip at the `arrow` point of the `LinePlace`, 7.5 points long and 8.4
  points wide ([The places: lines](/spec/08b-places-lines.md)). For
  `down`: `M x y l −4.2 −7.5 h 8.4 Z`; for `up`: `M x y l −4.2 7.5 h 8.4 Z`;
  for `right`: `M x y l −7.5 −4.2 v 8.4 Z`.
- Where a line meets a box: see below.
- The title of a line is `<label of from> uses <label of to> — exact` (or
  `— approximate`), then `, ` and the words of how it was found (see
  [The card](/spec/12e-page-card.md)).
- The pointer on a line shows its title, as the browser shows a tooltip.
  A click on a line does nothing. A line takes no focus.

## A picture with many lines

Above **40 lines** in the view, a picture is a net: a person cannot follow
one line in it. Such a picture has many lines (D840, D842):

- At rest, in the structure view and in the impact view with no selected
  part, each line has the strength 0.13. The lines then show where the
  relations are, and no more.
- A part under the pointer (on the map or in the tree), with the focus of
  the keyboard, or selected shows its lines with the looks above, and the
  lines of the other parts do not show. When the pointer leaves, the box
  with the focus of the keyboard shows its lines again.
- The note under the bar says `Select a part to see its lines.` in the
  structure view and in the change view ([The interactive page](/spec/12a-interactive-page.md)).
  The words name no pointer: a tap on a touch screen selects a part too.
- The change view and the impact view show the lines of their answer
  ([The views](/spec/12c-page-views.md)).

The boxes, their contrast and the places do not change, and a picture with
40 lines or fewer keeps its lines. The picture of a request
([33a](/spec/33a-request-map.md)) keeps its own rule for quiet lines at rest.
In the impact view with a selected part, above 40 lines it shows only the
relations of this part; the lines of the first picture stay, with the
strength 0.13, so a person still sees the way of a request. The rule is only a rule of the drawing: the snapshot and the committed map have
the same relations as before.

## Where a line meets a box

A line meets a box at a port that the tool calculated
([The places: lines](/spec/08b-places-lines.md)): on the top side, on the
bottom side, or at the middle of a side for a line to the next box. The
rule: **no line ends or passes under a word of a mark or the word
`description not updated` of any box, in any view, and each arrow head is
seen whole.** It holds by construction:

- The words of a mark are inside the box, in the flow of its text
  ([The views](/spec/12c-page-views.md)); nothing of a box is drawn
  outside its shape.
- No line goes inside a box (08b, check 3), the arrow head is outside the
  box (its tip on the side), and the boxes are above the lines.

A word on a border could not keep the rule: the widest word of a mark is
about 137 points and `description not updated` about 152, on a side of
204 points, and the ports use the middle 76 % of a side (up to 20 ports
on one side in `example-fleet`), so each word on a border would cover
ports. The tests check the rule on the places of each level of each
example: no arrow head and no point of a path is in the zone of a word
that the box can carry, with the widest word (6.2 points for each
character of 10px).

# The pointer and the click on a box

| Action | Result |
| --- | --- |
| The pointer comes on a box, or the box gets the focus of the keyboard | the box takes the look "under the pointer", its lines take their look "under the pointer", and its row in the tree is marked (D94) |
| The pointer leaves the box, or the focus leaves it | these looks go away |
| A click on a box | selects the part; a click on the selected box removes the selection |
| Enter or Space on a box with the focus | the same as a click |
| A double click on a box of the level that has parts inside | opens the part |
| A click on `<n> inside ›` | opens the part |
| A click on the empty stage (not after a move) | removes the selection |

A box is `role="button"` with `tabindex="0"`, `aria-pressed` true when it
is selected, and the label `<kind word> <label>`, then `, <mark word>`
when it has a mark. When the page draws a level again, the box that had
the focus keeps it. These looks change no position (D81).

# The fit, the size and the move

The page shows a part of the picture through the `viewBox` of the SVG.
The scale k is the width of the stage in px divided by the width of the
`viewBox`. The places never change (D96); only the `viewBox` changes.

## The fit

**From `0.1.0-alpha.6`** the fit has no room for a title (ah = ch − f − 8) and goes up to 1.5 ([The folder map: the layout](/spec/20b-folder-pictures.md), "The fit in the window", D257).

Let cw, ch be the width and the height of the stage in px, W, H the size
of the picture that the view shows, f the height of the line of facts
(32 px), which lies over the bottom of the stage, and
ah = ch − 26 − f − 8 (the room of the title at the top, 26 px, and 8 px
above the line of facts).

1. c is the room of the small card: the width of the stage at the right
   of the left side of the card (its 380 px and 10 px at its right:
   390 px). With no card, with the large card, or with the folded card
   (D1076), c = 0.
2. free = cw − c: the free width, at the left of the small card.
3. fit(a) = min(a / W, ah / H, 1.2), and k = fit(free − 16).
4. The `viewBox` is: width cw / k, height ch / k,
   x = (W − free / k) / 2, y = −26 / k − max(0, ah / k − H) × 0.35.

**From `0.1.0-alpha.8`** (D331) the card never changes k: k = fit(cw − 16),
with or without the card, and x = (W − max(free, W × k + 16) / k) / 2. So
a picture that is narrower than the free width is centred at the left of
the card, and a wider picture starts 8 px from the left side of the stage
and goes under the card. "Showing a box" then moves the selected box to
the left of the card. The one exception is an address that the page follows
([35a](/spec/35a-follow-one-address.md), "The size"; D854).

The core calculates these sizes, and the snapshot has them (D1096). The structure view and the impact view draw the places of `now` of a
level when it has them (D271), and the change view draws the places.
W, H (D171): in the change view, the `width` and `height` of the places.
In the structure view and the impact view, the same less the room at the
right and at the bottom that only the change view takes: the room of the
boxes with `changeOnly` and of the frame with `frame.height`, measured
against the boxes of now, the box of the open part and the frame with
`frame.heightNow`. A removed part has a place of its own after the other
parts (D92), so without this the fit of these two views left an empty
band of the size of that row under the boxes. The places do not change,
so the boxes keep their places relative to each other in the three views
(D38); only the scale and the place of the picture in the stage can
change.

**Automatic.** The picture is automatic after each fit (the fit of a
level, of the first layout, of `Fit`, of the tree, of a new window). It
stops being automatic only when the reader moves or sizes it: the wheel,
a pinch, a move with the pointer, `+` and `−` (D191). A move that the
page makes itself does not change it: the move of "Showing a box" (after
a fit, a new selection in the map or in the tree, or a focus of the
keyboard) and a new size of the stage alone (the note). So after a
selection moved the picture, a new view still fits again; after the
reader moved or sized the picture, a selection does not make it
automatic again.

So the level is centred in the free width, and a low level is a little
above the middle. Until `0.1.0-alpha.7`, when the small card showed, the
complete level was at its left, for each level: no box was under the card
after a fit (D96). From `0.1.0-alpha.8` (D331) the zoom does not count the
card, so the text of the boxes stays readable: a part of a wide level can
be under the card, and the selected box is always at its left. In a
narrow window a large level can fit below 0.25; the reader can make it
larger.

The page fits the level: when a level is drawn for the first time after
the open part changed (when the card is small); at the first layout of
the page; when the tree is hidden or shown; at a click on `Fit`; and,
while the picture is automatic, when the view changes (in each direction,
so the change view shows its removed parts, and the other views have no
empty band) and when the window changes its size (D171). After the reader
moved or sized the picture, a new view or a new window moves nothing: k
stays, and the picture stays at its place in the window, as for a new
size of the stage alone. When the card is large, the fit waits
until the card is small again. The free width at that moment counts: a
fit with the small card uses the width at its left, a fit with no card
the full width.

The page does not fit when only the stage changes its size, for example
when the note under the bar shows, goes away or takes a second line. Then
k stays, and the picture stays at its place in the window: the `viewBox`
takes the new size of the stage, and its y changes by the move of the top
of the stage, divided by k. So the zoom and the move of the reader stay
when a view or a selection changes the note.

**From `0.1.0-alpha.8`** (D326, D331): while the picture is automatic, the
page also fits when the small card opens or closes, because the free
width changes, as it does for a new window. The zoom does not change
(D331): only x changes, and then "Showing a box" moves the selected box
to the left of the card. When the card closes, the picture is centred
in the full width again, at the same zoom. The card that shows another
part on the same level does not change the free width, so it does not
fit. A new part can make the note one line higher or lower, so the page first
counts the new size of the stage, and then shows the box. (D326 first fitted the level in the free width; at 1440 × 900 the
zoom went from 84 % to 60 %, and the text of the boxes was too small to
read.)

**The head of the frame** (D331): when the left side of the frame is
outside the stage, the head of the frame moves to the right in the
frame, so that it starts 8 px from the left side of the stage, but never
past the right side of the frame. So the head is never cut at the left
side of the stage, after a move of the page or of the reader. Only the
`transform` of the head changes, at each change of the `viewBox`.

## The dot grid

The stage has a grid of dots that moves with the picture (D499), so
that a move or a size of the reader is easy to see on an empty part of
the stage.

- The picture has one dot each 20 points in x and in y, from the point
  0, 0 of the picture.
- The step of the dots on the screen is 20 × k px. When it is less than
  12 px, the page doubles it until it is 12 px or more; when it is more
  than 48 px, the page halves it until it is 48 px or less. So the dots
  never become a grey haze when the picture is small, and never become
  far apart when it is large.
- The offset of the dots is (−x × k) mod step and (−y × k) mod step, with
  x and y of the `viewBox`.
- The page sets the step and the offset as the CSS custom properties
  `--dot-step`, `--dot-x` and `--dot-y` of the stage, at each change of
  the `viewBox`: the fit, a size, a move, a new size of the stage and
  each step of the motion between two views. The stage draws the dots
  with one `radial-gradient` background; the dots are no element of the
  SVG.

After the reader moved or sized the picture, the page does not fit when
the card opens, closes, or shows another part on the same level: k
stays, and the parts do not move (D96), except for the move of "Showing a
box". After the card closes, the picture stays where it is; `Fit` then
uses the full width.

The page never fits because a person folds or shows the card (D1076,
[12e](/spec/12e-page-card.md)), or because a folded card shows another part: k
and the place stay. `Fit`, a new level and a new size of the window then use the
full width.

## Showing a box

The free area of the stage is the stage less the room c of the small card
at the right and the line of facts at the bottom. A box must show:

- after the selected part changes, or after a fit with a selected part,
  when the card is small: the selected box;
- when a box gets the focus of the keyboard (`:focus-visible`): that box.

When such a box is not completely in the free area, the picture moves by
the smallest amount that shows it, with 16 px of space to the side that
it passed; a box that is wider or higher than the free area less 32 px
goes 16 px from its left or top side. k never changes, so opening the
card on a box under it keeps the zoom of the reader and only moves the
picture enough to show the box at the left of the card.

## The size and the move

- The scale is between 0.25 and 3 (25 % and 300 %). A fit is at most 1.2,
  and can be below 0.25 (see "The fit"); then `−` keeps k.
- `+` multiplies k by 1.25 and `−` by 0.8, around the centre of the stage.
- The wheel with Ctrl or Cmd (and a pinch on a trackpad) multiplies k by
  e^(−deltaY × 0.01), around the pointer.
- The wheel without a key moves the picture by deltaX and deltaY px (a
  trackpad moves it in two directions). The page takes the wheel from the
  browser on the stage, when the map is active (below).
- **From `0.1.0-alpha.8`** (D332, issue 13): over the card (small or
  large) and the legend, the page does not take the wheel. So the wheel
  scrolls the content of the card, and the picture does not move. The
  picture moves only when the pointer is over the map. In a frame, the
  same: the wheel over the card scrolls the card, not the page around
  the frame.
- A press of the main button on the empty stage, then a move, moves the
  picture with the pointer. The pointer is `grab`, and `grabbing` during
  the move. A press and a release less than 3 px apart is a click.
- The size and the move are not part of the position (D81).

## The map in a frame

When the page is in a frame (it is not the top window), the map is first
**not active** (D170): the wheel, also with Ctrl or Cmd and the pinch of a
trackpad, does nothing on the map and the page does not prevent it, so
the page around the frame scrolls (or zooms) as on any other place.

- A press of a pointer in the stage (a box, the empty stage, the card,
  the legend, the controls of the size) makes the map **active**: from
  then on the wheel sizes and moves the picture as above. The same press
  keeps its effect: it selects a box, starts a move, presses a button.
- The map stops being active at a press of a pointer outside the stage
  (the bar, the tree), when the window of the frame loses the focus (for
  example at a click in the page around the frame), and with Escape as
  its last step ([The keys](/spec/12f-page-position-keys.md)).
- While the map is active, a border of 2 px in `--accent` lies inside
  the stage, over each thing on it, and takes no pointer. The same token
  on both grounds; there is no text and no hint.
- In the top window (a page of `ikarita open`, a file, a shared link)
  the map is always active and has no border: the wheel moves the
  picture at once, as before.
- The page knows that it is in a frame by `window.self !== window.top`.
  This comparison is allowed with a frame of another origin; the page
  takes a refusal as "in a frame". It reads nothing of the page around
  it.
- The keys and the buttons do not change. Touch in a frame: a touch
  does not make the map active, and a move of one finger never moves the
  picture: the page takes no pointer move of the type `touch` for the
  move with the pointer, and sets no `touch-action`, so the browser
  scrolls the page around the frame. A tap still selects a box, or
  removes the selection on the empty stage. So a reader of a phone in a
  frame cannot move the picture with a finger; `+`, `−`, `Fit`, the tap
  and the keys stay. In the top window a move of one finger still moves
  the picture. In a window under 1024 px, a page with an address follows
  each finger, also from a box, and two fingers zoom
  ([12h](/spec/12h-page-narrow.md)).

### A bare map

The home page of the site has the name, the tabs of the views and a link to the
complete page around its frame. When the frame has the name `bare-map`, the map
leaves out what this page says already (D926): the bar, the line of the
snapshot when it says nothing about a change or a selection, and the box of
the repository at home, whose place the picture takes. So the picture is larger.
Each other frame keeps the complete page, because a person can put a page of
`ikarita open --out` in their own page and needs the views there.

## A new level

When the open part changes, the boxes and the lines of the new level come
in with a change of opacity from 0.15 to 1 in 250 ms (ease-out). When the
browser asks for reduced motion, there is no such change.

## The motion between two views

From `0.1.0-alpha.7`, when the view changes and the open part stays, the
picture moves from the drawing of the last view to the drawing of the new
view in 200 ms, ease-out (D292, issue #6). The boxes, the frame, the
`viewBox` of the fit, the routes of the lines and their arrow heads move
together; a route that changes goes through the forms between its old and
its new points. A box or a line that only the new view has comes in
during the second half. The tool calculated both drawings (D91): the page
only goes between them, and at the end each element has exactly the
attributes of the new view. A new view during a motion stops it. A move
or a size of the reader during the motion keeps its `viewBox`. When the
browser asks for reduced motion, the picture jumps, as in
`0.1.0-alpha.6`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D29, D98, D204, D215, D216 | The shape of each role; The sign of a role |
| D33, D111 | The text of a box of the level (badges) |
| D432, D450 | The text of a box of the level (a long label) |
| D38 | The SVG |
| D48 | The line |
| D52, D117 | The text of a box of the level |
| D81 | The pointer and the click; The size and the move |
| D91 | The introduction |
| D93, D115 | The line |
| D94 | The pointer and the click on a box |
| D95 | The box of an outside part; The box of the open part and the frame |
| D96 | The fit; Showing a box |
| D170 | The size and the move; The map in a frame |
| D332 | The size and the move |
| D171, D191, D271, D326, D331 | The fit |
| D292 | The motion between two views |
| D499 | The box of the open part and the frame (the soft panel); The dot grid |

# Related

- [The interactive page](/spec/12a-interactive-page.md)
- [The views and the marks](/spec/12c-page-views.md)
- [The card](/spec/12e-page-card.md)
- [The grounds and the tests](/spec/12g-page-grounds-tests.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The places: lines](/spec/08b-places-lines.md)
