---
type: Spec
title: "ikarita v0 spec — the interactive page: the views and the marks"
description: "Specifies the three views of the interactive page, each mark with its colour on ink and on paper, its sign, its word and its border, the marks on boxes, on lines and in the tree, the summary of the change view, the impact view and its sentence, the legend panel and the legend of each view, and the rule of contrast."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T21:14:31+09:00" }
---

This file specifies what each view of the interactive page shows, and how
the page draws each mark. Which part or line has which mark in the change
view comes from the change data
([The core: the change](/spec/07c-core-change.md)). The compared point and
its words are in [The compared point](/spec/13a-compared-point.md). The
impact walk is in [The core: the impact](/spec/07d-core-impact.md). The
drawing of a box and of a line at rest is in
[The map of a level](/spec/12b-page-map.md).

# The three views

v0 has three views of one map: the structure view, the change view and the
impact view (D38). The reader chooses one with the view tabs of the bar.
While the picture is automatic, a new view fits the picture again, also
after a selection moved it; after a move or a size of the reader, a new
view moves nothing ([The map of a level](/spec/12b-page-map.md), "The
fit"; D171, D191). A
part stays in the same place in the three views (D38): the places of a
level are the same, and only the marks, the strength of the lines and the
boxes and lines that only the change view shows are different.

| View | Shows | Marks |
| --- | --- | --- |
| Structure | the boxes and the lines of now | none |
| Change | the boxes and lines of now, plus the removed ones: the picture `change` of the level when it has one (14a) | new, changed, removed, may be affected, description not updated (D38, D44, D51, D53) |
| Impact | the boxes and the lines of now | used by and uses, direct and indirect, of the selected part (D47, D49) |

What each part does is text on the box and on the card in each view
(D38). The card shows in each view (D43).

# The marks

A mark is never a colour only: each mark has a colour, a sign and a word,
and some have a border pattern (D99). The colours are those of D115.

| Mark | Token | Ink | Paper | Sign | Word on a box | Border of a box |
| --- | --- | --- | --- | --- | --- | --- |
| new | `--new` | `#9ece6a` | `#4e6832` | `+` | `+ new` | solid |
| changed | `--changed` | `#e0af68` | `#7e590d` | `~` | `~ changed` | solid |
| changed inside | `--changed` | `#e0af68` | `#7e590d` | `~` | `~ changed inside` | solid |
| removed | `--removed` | `#f7768e` | `#b81d45` | `−` (U+2212) | `− removed` | dashed: `7 4` |
| may be affected | `--affected` | `#bb9af7` | `#7a3fbf` | `!` | `! may be affected` | dotted: `1.6 3.4`, round ends, 2 points; the light look (below) |
| used by | `--usedby` | `#7dcfff` | `#016675` | `▲` | `▲ used by · direct`, `▲ used by · indirect` | solid |
| uses | `--uses` | `#ff77c6` | `#b02a6b` | `▼` | `▼ uses · direct`, `▼ uses · indirect` | solid |

A part has the mark "changed" also when a part inside it is new, changed
or removed (D44); the box then says `~ changed inside`. The colour of the
lines at rest (the accent) is `#22c55e` on ink and `#2e7de9` on paper
(D93, D115). The accent is never the mark of a part.

## A mark on a box

- The border of the shape takes the colour of the mark, 1.6 points wide,
  with the pattern of the table. The extra line of the shape takes the
  same colour.
- The fill is the **wash** of the mark: `color-mix(in srgb, <mark> 16%,
  --box)` on ink and 12 % on paper (the token `--wash`).
- **The light look** (D843): the fill is `--box`, and the word of the mark
  has the background `--box`, with its text and its border in the colour of
  the mark. "May be affected" has it in each picture, because it can be on
  most boxes, and then the new, the changed and the removed parts must
  stand out. The impact view uses it too (below).
- The word of the mark is the first item of line 1 of the text of the
  box ([The map of a level](/spec/12b-page-map.md)), so at the top left,
  inside the box. Its look: 700 10px, line height 12 px (14 px high with
  the border, as a chip), padding 0 6 px (0 4 px in a quiet box), a 1 px border and a background
  in the colour of the mark, text `--bg`, one line; it is never wider than
  the line. On a box with a mark, the kind word and each chip after the
  word show only when they fit whole on line 1 (they stay in the tooltip,
  the aria label and the card).
- A mark never cuts a name (D789). A small box, an open folder and a path
  box ([33a](/spec/33a-request-map.md)) show only the sign, 14 points wide.
  In a small box and an open folder it takes the place of the icon. The
  complete words are in the tooltip, the aria label and the card.
- The words of a mark are never on a border of the box: see "Where a line
  meets a box" in [The map of a level](/spec/12b-page-map.md).
- An open folder with a mark has the border of the mark and not its fill: what
  is in it did not all change (D1098). It keeps its words at the right, and a
  small box too.
- The kind word and the words at the right on a box with a mark take `--soft`.
- The label of a removed part has a line through it, 1.5 px thick.
- A box that is selected keeps its border `--text`, 2.4 points (the word
  of the mark still says the mark).

## The mark "description not updated"

In the change view, a part that changed and whose description did not
change has the mark "description not updated" (D53; which parts:
[The core: the change](/spec/07c-core-change.md)). It is a second word,
inside the box: a line of its own under the description, which then shows
one line at most (cut with `…`), 1 px below it, at the left. On an outside
box, which has no description, it is the line under the label, and the
text of that box then has a padding of 3 px at the top, 6 px at the sides
and 2 px at the bottom. A database has the word too, under its first fact
(D1017). The words `description not updated`, 600 10px,
line height 12 px, padding 0 6 px, a 1 px border `--earth`, background
`--box`, text `--earth`. It is a word and a colour, so it is not a colour
only.

## A mark on a line in the change view

| Line | Colour | Width | Strength | Dash | Sign |
| --- | --- | --- | --- | --- | --- |
| new | `--new` | 2 | 1 | solid, or `5 4` when approximate | `+` |
| removed | `--removed` | 2 | 1 | `7 4` | `−` |
| no change | `--accent` | 1 | 0.32 (D145) | solid, or `5 4` when approximate | none |

- A new line and a removed line carry their sign (D99), because the mark
  "new" and the accent of ink are both green. The sign is a square of
  14 × 14 points, filled `--box`, with a 1 point border in the colour of the
  line, and the sign in its middle: 700 12px, the colour of the line.
- The place of the sign: the point at half of the length of the path. When
  that point is less than 12 points from a border of the frame that the
  view draws (its y is within 12 points of the top or of the bottom, and its
  x is between the x of the frame − 12 and its right side + 12), the page
  tries the points at 0.4, 0.6, 0.3 and 0.7 of the length, in this order,
  and takes the first that is not near a border; else the half.
- The lines with a mark are drawn above the lines with no change.
- A picture with many lines ([The map of a level](/spec/12b-page-map.md))
  shows only the new and the removed lines at rest (D842). When more than
  40 lines are new or removed (a new crate, for example), it shows none at
  rest: "all is new" is on the boxes. The lines of the part under the
  pointer, with the focus, or selected always show.
- The lines of the part under the pointer, and of the selected part, keep
  the look of [The map of a level](/spec/12b-page-map.md) (strength 1).

# The change view

- A box with no mark is quiet, at its place, when the picture has a mark
  ([38a](/spec/38a-only-the-change.md), D1125).
- The marks of each box and of each line of the level come from the change
  data ([The core: the change](/spec/07c-core-change.md)). The box of the
  open part has the mark of its box on the level above.
- The note under the bar starts with the summary (D99): four counts, 6 px
  apart, then 10 px of space, then `Boxes in this picture, `
  (D1133) and the words of the compared point, which go on with `compared with`, of
  [The compared point](/spec/13a-compared-point.md). Each count is
  `<sign><n> <word>`: `+<n> new`, `~<n> changed`, `−<n> removed`,
  `!<n> may be affected`. n is the count of `counts` of the level in the
  change data ([The core: the change](/spec/07c-core-change.md)): the boxes
  that the change view shows, the outside boxes included and the box of
  the open part not; "changed" counts "changed" and "changed inside". A
  count: 700, padding 0 6 px, a 1 px border and the text in the colour of
  the mark, the wash as fill, one line. A count with n = 0: weight 500, text `--quiet`, border
  `--line-bright`, no fill. A comment of a pull request counts the changed
  parts and not the boxes ([37a](/spec/37a-pull-request-comment.md)), so the
  page says what it counts.
- With no compared point, or when the map of the compared point cannot be
  made, the change view shows the boxes and lines of now with no mark, and
  the note shows, in place of the summary, the words of
  [The compared point](/spec/13a-compared-point.md) that say why.

**One new relation has one line** (D988). A new line to or from an open
folder can repeat what the lines of its rows show: `api/` → `lib/` and
`api/` → `payments.ts`. The quiet line of the folder does not show when
other marked lines, between the same parts or parts inside them, show each
relation behind it. It shows when the folder is selected or under the
pointer. A line with a word always shows.

In the page of the local server, the list of the commits with their reasons
stands beside the picture, and a person can select one
([36a](/spec/36a-where-and-why.md)).

# The impact view

The reader selects one part. The impact view shows the parts that use it
("used by") and the parts that it uses ("uses"), each with its own name
and colour (D47), direct in a strong look and indirect in a light look
(D49).

The script runs the walk of [The core: the impact](/spec/07d-core-impact.md)
when the reader selects a part: the seeds (the selected part; for the open
part, the parts of the level), the walk on the lines of now of the level
("uses" and "used by"; depth 1 is direct, 2 or more is indirect), one
mark for a box in both walks, and the mark of each line. A test checks
that the script and the core give the same marks (see
[The tests](/spec/12g-page-grounds-tests.md)). This file gives the looks:

| Thing | Direct (strong) | Indirect (light) |
| --- | --- | --- |
| "used by": the box | the border 1.6 points, the wash, the filled word | the border 1 point, the light look, and only the sign `▲` (D841) |
| "uses": the box | the border 1 point, the light look, with the word | the same with only the sign `▼`, and the opacity 0.4 |
| "used by": a line | the mark colour, 2.4 points, strength 1 | the mark colour, 1.2 points, strength 0.8 |
| "uses": a line | the mark colour, 1.2 points, strength 0.8 | the same |

**The view answers one question: what can break if I change this part?**
So "used by" is strong, and "uses", which is not the question, is quieter
(D841). The complete word of a mark with only its sign is in the tooltip,
the aria label and the card.

In a picture with many lines ([The map of a level](/spec/12b-page-map.md))
only the direct lines show at rest: the lines of the selected part (D840).
When the open part is selected and more than 40 lines are direct, none
shows at rest. No box moves: the places are those of the structure (D38).

**The way of a box** (D841). A box with a mark that is under the pointer
(on the map or in the tree) or has the focus of the keyboard shows why it
has the mark: each shortest way of lines between it and the selected part.
The lines of the ways take the colour of their mark, 2.4 points, strength
1; the boxes on them take the look "under the pointer", with the opacity
1; the other direct lines take the strength 0.3. Its other lines do not
show with it. An indirect box says one of these ways in words, after the
word of its mark in the tooltip and the aria label, in the direction of
"uses": `▲ used by · indirect: AudiosTable.php → SentencesTable.php →
TagsTable.php`. The words and the lines come from one walk, and each step is
a line of the map (D1172). A step with no box has its name too: a helper
under `+N more`, or the open folder. A tap on a touch screen selects a box, so it shows the
lines of that box and not its way.

- Each line with no mark has the strength 0.2 (D145). Each box that is not a
  seed, not the box of the open part and has no mark has the opacity 0.4.
- The selected box has the look "selected". When the box of the open part
  is selected, the boxes inside the frame are not dimmed.
- What is inside the selected part belongs to it (D987). In an open folder,
  the boxes and rows inside have their normal look, with no mark of "used
  by" or "uses", also when a line goes from one to another. The numbers of
  the note and of the card do not count them. This is one rule for each
  open folder, of each framework.
- The lines of a box with no mark under the pointer, or with the focus,
  take `--accent` at strength 1 (D93, D115).
- With no selected part, the impact view shows no mark, and the note says
  `Select a part to see what can break if you change it.`
- A box that the change view only shows is never selected in the impact
  view (see [The position](/spec/12f-page-position-keys.md)).

## The sentence of the impact view

With a selected part, the note under the bar says the message of the
view in one item (D187): "If I change this part, what can break?" It is
in the note, so it covers no part of the map. X is the label of the
selected part, in bold (`--text`); n is the number of parts that use it
directly, i the number of the other parts of the walk "used by", and m the
number of parts that it uses directly
([The core: the impact](/spec/07d-core-impact.md)). The direct number is
first, because these parts break first (D841). The parts that it uses
indirectly are only on the card.

| Case | Words |
| --- | --- |
| n > 0 | `▲ If you change X, <n> parts that use it may break.` (n = 1: `1 part that uses it`); with i > 0, `, and <i> more through them` before the full stop |
| n = 0 | `Nothing in this picture uses X.` |
| m > 0 | then ` ▼ It uses <m> parts.` (m = 1: `1 part`) |
| m = 0 | then ` It uses no other part in this picture.` |

The counts are the ones of the lines of the picture, so a sentence with 0 says
`in this picture`. A picture of a folder does not draw each relation, and
`on the map` was then false.

The text is `--soft`. The signs `▲` and `▼` are 700, in `--usedby` and
`--uses`, and hidden from a screen reader (`aria-hidden`): the words say
the same. For example: `▲ If you change shop-core, 5 parts that use it
may break. It uses no other part in this picture.`

# The marks in the tree

The tree shows a mark at the right end of a row (D107: in the change view
only new, changed and removed; "may be affected" in the tree is after
v0):

| View | Part | Mark in the row |
| --- | --- | --- |
| change | new, changed, removed | `+`, `~`, `−`, filled |
| change | changed inside | `~`, light |
| impact | a box of the level with a mark | `▲` (used by) or `▼` (uses); filled when direct, light when indirect |
| change | a file or a folder with no part (D756) | `+`, `~` or `−`: a new, changed or removed file; a folder when all its files are new or removed |
| change | a closed row with no mark and with a row inside that has a mark | `~`, light; tooltip `~ changed inside this folder` (D167) |
| impact | a closed row with no mark and with a part inside that has a mark | `▲`, `▼` or `▲▼` (the marks inside), light; tooltip for example `▲ used by, ▼ uses · inside this folder` (D167) |

A folder row has no mark when it is expanded (its rows show their marks)
and in the structure view. The source folder row of the root crate and
the row of the repository that carries the part of the root folder have
the mark of that part ([The tree](/spec/12d-page-tree-path.md)).

A mark in the tree: at least 17 px wide, 16 px high, padding 0 3 px, a
1 px border in the colour of the mark, 700 12px, line height 14 px,
centred. A mark never gets smaller, in the tree and in the picture (D1114):
in a full row of a frame or in a small box the text gives way, with `…`.
Filled: background in the colour of the mark, text `--bg`.
Light: the wash as background, text in the colour of the mark. Its
tooltip is the word of the mark. The row of a removed part shows only in
the change view, with its name through a line and in `--removed`.

# The legend panel

The panel lies over the stage: 12 px from the left, 40 px from the bottom,
400 px wide, at most the height of the stage − 60 px, its own vertical
scroll, background `--raise`, a 1 px border `--text`, padding 14 px 16 px.
The button `Legend` of the line of facts
([The interactive page](/spec/12a-interactive-page.md)) shows it. It has
the role `dialog` and the label `Legend`. It shows only the marks and the
signs of the current view (D184): the heading `Marks in this view` (700
10.5px, capitals, letter spacing 0.05em, `--quiet`), then the entries of
the view ("The legend of each view"). What the map did not look for is not
in the panel: see [The card](/spec/12e-page-card.md) (D186).

**From `0.1.0-alpha.9`** the last line of the panel, under the entries,
names the tool and the version of the view: `Version: ikarita <version>`
(D345). It is 400 10.5px/14px mono, `--quiet`, with a 1 px `--line`
border above it, 8 px of padding above the text and 10 px of margin above
the border. The version is the version of the view that runs: the
version of the tool in the pages of `open` and of `open --out`, and the
version of the share in a shared map, because the service serves the
view of that version (D84).

**From `0.1.0-alpha.16`**, in the pages of `open` and of `open --out`
only, when the committed map is older than the tool (`map-older`,
[Freshness: the CI job](/spec/11c-freshness-ci.md)), one more line
follows: `The map files in docs/ikarita/ were made by ikarita <version>.
Run ikarita map or commit to update them.` (`docs/ikarita/` and
`ikarita map` in the code style). It names the files, not the page: the
installed tool made the page. It is 12px, in `--earth`, the colour of
`not updated`, 6 px under the line `Version:`. The button `Legend` then
has a dot: 8 px, `--earth`, a 2 px ring of `--bg`, 4 px over its top-right
corner, and the title `The map files in docs/ikarita/ are older than ikarita
<version>`; its name stays `Legend`. The page gets the version of the map
from a `<meta name="ikarita-map-older">`, not from the snapshot, so a
shared page never shows the line or the dot (D497).

A change of the view or of the level draws the panel again and keeps it
open. Escape, the button `Legend` and a large card close it.

**From `0.1.0-alpha.47`** the panel says how to close it (D1075):

- The button `Close` is at the right of the heading, with the words and the
  look of the `Close` of the card ([The card](/spec/12e-page-card.md)). The
  heading and the button stay at the top of the panel when it scrolls. The
  focus then goes to the button `Legend`. When Escape closes the panel and
  the focus is in it, the focus goes there too.
- A click on the map outside the panel closes it, and also does its usual
  work: it selects a box, opens it or a folder of the path, or removes the
  selection. A press and its release on one box is a click. A drag of the
  map, the wheel, a zoom and a click in the panel keep the panel. A click in
  the tree or in the bar does what it did before.
- In a window narrower than 1024 px the panel has the width of the screen
  ([The page on a phone](/spec/12h-page-narrow.md)). Only a page in a file
  (`open --out`) scrolls sideways there
  ([A narrow window](/spec/12a-interactive-page.md)), and its panel does not:
  it is 12 px from the left of the window, at most as wide as the window
  − 24 px, and at most 70 % of its height.
- The panel lies over the card where the two meet.
- It is the same in each mode of the page: `local`, `file` and `shared`. A
  map that an older version shared keeps the view of its version (D84).

# The legend of each view

**From `0.1.0-alpha.6`** the entries of the frame and of the outside box change, and the grey line `contains` and the folder have entries ([The folder map: the layout](/spec/20b-folder-pictures.md), "The legend"). The marks of a folder box, its inside counts and the sentence of the impact view for a folder are in [The folder map](/spec/20a-folder-map.md) (D254).

The legend panel lists the entries of the view, each as a sample (30 px wide) and its words
(12px, `--soft`). When a part is open, the list starts with the frame and
the outside box. Each entry has a word or a sign with its colour, so that
the legend never relies on a colour only (D99).

| View | Sample | Words |
| --- | --- | --- |
| each, when a part is open | the frame | `The open part: a frame around its parts, with its box at the top-left corner. Its related parts outside are outside the frame.` |
| each, when a part is open | an outside box | `A related part that is outside the open part.` |
| structure | a solid line | `An exact relation: "A uses B". The arrow is at the part that is used.` |
| structure | a dashed line | `An approximate relation: the map found it by a name, and it can be wrong.` (D233: the words name no language, because a `use` line, a path in the code and a folder that two websites can build each give an approximate relation) |
| change | a box, new | `+ new` |
| change | a box, changed | `~ changed, or a part inside it changed` |
| change | a box, removed | `− removed` |
| change | a box, may be affected | `! may be affected: it directly uses a changed part, or it is a data store that a changed part uses` |
| change | the word `description not updated` | `The part changed, and its description did not.` |
| change | a new line with `+` | `a new relation: a "+" sign on the line` |
| change | a removed line with `−` | `a removed relation: a "−" sign, and the line is dashed` |
| change | a quiet line | `a part or a relation that did not change: quieter, or hidden in a picture with many lines` |
| impact | a box, used by, direct | `▲ used by, direct: it uses the selected part` |
| impact | a box, used by, indirect | `▲ used by, indirect: through other parts. Point at it to see the way.` |
| impact | a box, uses, direct | `▼ uses, direct: the selected part uses it` |
| impact | a box, uses, indirect | `▼ uses, indirect: through other parts` |
| each, only when the map has an outside service | the sign of the role ([The map of a level](/spec/12b-page-map.md)) | `An outside service: a service of another owner that the code calls.` |
| each, only when the map has a job | the sign of the role | `A job: code that runs on a time or on a message, not on a request.` |
| each, last, only when n is not 0 | the words `no description yet` | `The part has no description. This map has <n> of <m> parts with no description.` (m = 1: `1 part`) |

In the last entry, n is the number of code parts of the whole map with no
description, and m the number of code parts
([The core: the map data](/spec/07a-core-map.md), D52).

The samples: a box is 26 × 16 px with a 2 px border in the mark colour and
the wash (dashed for removed; dotted and `--box` for may be affected; 1 px
and `--box` for indirect and for uses, and the opacity 0.5 for uses,
indirect; 1 px `--line-bright` and `--box-out` for an outside
box). A line is 26 px wide, 2 px, `--accent` at strength 0.55 (dashed when
approximate; `--new` or `--removed` at strength 1 with the sign in a
12 × 12 px square for a new or a removed line; strength 0.32 for a quiet
line). The frame is 26 × 18 px with a 1 px border `--line-bright` and a
small box of 11 × 6 px at 2, 2 with a 1 px border `--box-line`. The word
`description not updated` has the look of the word on a box; the words
`no description yet` are italic 11px in `--earth`, as on a box.
A word entry puts its sample over its words. Words between backticks are
in the code style.

# Contrast

- Each text of the page has a contrast of 4.5 to 1 or more with its real
  background, on ink and on paper. The marks, the signs and the borders
  that carry information have 3 to 1 or more.
- The tokens of [The grounds](/spec/12g-page-grounds-tests.md) meet this.
  These pairs are near the limit and need care when a token changes:

| Pair | Ink | Paper |
| --- | --- | --- |
| `--muted` on `--bg` (only on `--bg`; elsewhere use `--quiet`) | 4.54 | 4.78 |
| a mark colour as text on its wash (removed on ink; each mark on paper) | 4.57 | 4.62 to 4.98 |
| `--bg` as text on a filled mark (paper) | — | 4.79 to 5.14 |
| `--quiet` on `--panel-3` | 5.28 | 4.92 |
| the chosen ground, `--accent-strong` on `--accent-wash` over `--panel` and `--chrome` | — | 4.62 (4.24 with the paper value `#1a59b4` before; the test of the page found it) |

- On a box with a mark, a secondary text takes `--soft`, not `--quiet`.
- The automatic check measures each of these pairs
  ([The tests](/spec/12g-page-grounds-tests.md)).

# Details of the drawing

These rules complete the sections above (slice 17b):

- No line ends or passes under a word of a mark, in any view, and each
  arrow head is seen whole: the words are inside the box, and no line goes
  inside a box (see "Where a line meets a box" in
  [The map of a level](/spec/12b-page-map.md)).

- The frame of the open part keeps the look of
  [The map of a level](/spec/12b-page-map.md) in each view; only the box of
  the open part takes its mark.
- A box with a mark keeps the colour of its mark under the pointer and
  with the focus; only the look "selected" changes its border.
- In the change view, a line with a mark keeps its colour under the
  pointer and when its part is selected; it takes the width of
  [The map of a level](/spec/12b-page-map.md) (2, and 2.8 for the selected
  part).
- In the impact view, the lines of the selected part keep the look of
  their mark (they do not take the look of a selected line). With no
  selected part, the lines under the pointer have the look of the
  structure view.
- The tooltip of a removed line is `<label> uses <label> — removed`.
- The tooltip of the words of the compared point is the full commit, then
  ` · ` and the time of the case; only the full commit when the time is
  null.
- A selected part that the new view does not show (a removed part, after
  a change from the change view) is no longer selected.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D38 | The three views |
| D43 | The three views |
| D44 | The marks; The change view |
| D52, D184 | The legend panel; The legend of each view |
| D216 | The legend of each view (the signs of the roles) |
| D186, D1075 | The legend panel |
| D187 | The sentence of the impact view |
| D47, D49 | The impact view |
| D48 | A mark on a line (dash of an approximate line) |
| D51 | The marks (may be affected) |
| D53 | The mark "description not updated" |
| D93, D115 | The marks (the accent); The impact view (the lines under the pointer) |
| D99 | The marks; A mark on a line; The change view (summary); The legend of each view |
| D107 | The marks in the tree |
| D1114 | The marks in the tree (the width, also in the picture) |
| D145 | A mark on a line in the change view; The impact view |
| D167 | The marks in the tree (folder rows) |
| D191 | The three views (a new view fits again) |
| D840, D841 | The impact view; The sentence of the impact view |
| D842 | A mark on a line in the change view |
| D843 | A mark on a box (the light look) |
| D1125 | The change view (the quiet boxes) |

# Related

- [The interactive page](/spec/12a-interactive-page.md)
- [The map of a level](/spec/12b-page-map.md)
- [The tree and the path](/spec/12d-page-tree-path.md)
- [The grounds and the tests](/spec/12g-page-grounds-tests.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The core: the map data](/spec/07a-core-map.md)
- [The card](/spec/12e-page-card.md)
- [The core: the change](/spec/07c-core-change.md)
- [The core: the impact](/spec/07d-core-impact.md)
- [The compared point](/spec/13a-compared-point.md)
