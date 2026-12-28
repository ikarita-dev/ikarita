---
type: Spec
title: "ikarita v0 spec — the places: boxes and rows"
description: "Specifies how the core calculates the place of each box in the picture of one level: the input, the sizes, the rows, the order in a row, the frame and the box of the open part, and the output."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T08:02:00+09:00" }
---

This file specifies how the core calculates the place of each box in the
picture of one level. The tool calculates the place of each part and the
route of each line. The script in the interactive page only shows them and
answers the reader (D91). [The places: lines](/spec/08b-places-lines.md)
specifies the routes of the lines, the text form of the numbers, the
examples and the tests.

This file does not specify which boxes and lines a level has (that is
[The core: levels](/spec/07b-core-levels.md)), the colours, the strength of a line, the
shapes of the boxes or the fit of the picture in the window (that is
[The interactive page: the map of a level](/spec/12b-page-map.md)).

# The input

The core makes the picture of one level (D50, [The core: levels](/spec/07b-core-levels.md)).
The places need exactly this from it:

```text
LevelPicture {
  open:  StableName | null      // the open part; null for level 1
  boxes: [Box]
  lines: [Line]
}
Box  { part: StableName, band: Band, removed: bool }
Line { from: StableName, to: StableName, removed: bool }   // "from uses to"
Band = "code" | "store" | "job" | "beside" | "uses-level" | "used-by-level"
```

| Band | Meaning |
| --- | --- |
| `code` | a code part of the level |
| `store` | a part of the level that is not code: data, an outside service or a job (D204); from `0.1.0-alpha.7` data or an outside service |
| `job` | from `0.1.0-alpha.7`, a job of the level (21d, D284) |
| `uses-level` | a related outside part that uses a part of the level |
| `used-by-level` | a related outside part that a part of the level uses |
| `beside` | another App, in the picture of the App in the root folder (07b, D1085): only in the pictures of 33a and 33c |

- `removed` is true for a box when its part exists only at the compared
  point or is now on a different level (`07b`), and for a line when its
  relation exists only at the compared point; with no comparison, never.
- An outside part that uses a part of the level and is also used by a part
  of the level has the band `uses-level`.
- Each part has at most one box. Each pair (`from`, `to`) has at most one
  line. A line never has the same part at both ends. No line goes to or
  from the open part itself.
- A level has at least one box. A line to or from a removed box is removed.
- The places do not use the order of the input. Before step 1, the core
  sorts the boxes by `part` and the lines by `from`, then by `to`. Each
  sort in this file uses byte order of the stable name.

# The boxes of now and the boxes of the change view

A part stays in the same place in the structure view, the change view and
the impact view (D38). A removed part has a place of its own after the
other parts, so no other part moves (D92). The compared point can be
different from one page to the next. So the places of the parts that exist
now must not depend on the compared point.

- A **line of now** is a line that is not removed.
- A **box of now** is a box that is not removed and that has the band
  `code` or `store`, or at least one line of now (a moved part: none).
- Each other box is a **box of the change view only**: a removed box, or an
  outside box whose lines are all removed. The interactive page shows it
  only in the change view.

The calculation has three steps:

1. The rows and the order in each row of the boxes of now come only from
   the boxes of now and the lines of now ("The rows", "The order in a
   row").
2. The boxes of the change view only are added to the rows ("The boxes of
   the change view only"). A removed part of the level stays inside the
   frame of an open part.
3. The places, the frame and the routes are calculated one time from all
   rows. The change view draws them (D38, D135).
4. The structure view and the impact view draw the places of now ("The
   places of now", D271): the same rows without the boxes of the change
   view only. Each box of now keeps its x in the three views.

A different compared point can change: the height of the frame; the y of
the rows below a row that it adds, and below a border of the frame that
more lines cross; the width of the picture, which moves
all x by the same amount, when a row with a box of the change view only is
the widest row; the width of the frame, and so the x of the box of the
open part, when a row of removed parts is the widest row inside the frame;
the routes of the lines. It never changes the order of the rows of now,
the row of a part of now among them, or the order of the parts of now in a
row (D135). So the rows of the [committed map](/spec/09b-committed-map-pictures.md), which
the core calculates with no compared point, depend only on the code (D69).

# Sizes and distances

All values are in points of the picture. The page scales the picture. Each
number is defined in one place in the code.

| Name | Value | Meaning |
| --- | --- | --- |
| box size | 204 × 96 | a box of the band `code` or `store`, and the box of the open part |
| outside box size | 172 × 54 | a box of the band `uses-level` or `used-by-level` |
| gap x | 34 | the space between two boxes in one row |
| gap y | 54 | the space between two rows |
| margin | 30 | the space around the picture |
| row limit | 6 | the most boxes in one row |
| sweeps | 12 | the passes of the order in a row |
| frame pad | 40 | the space between the frame and the boxes inside it |
| frame inset | 14 | the space between the frame and the box of the open part |
| frame room | 80 | the free space at the right of the box of the open part |
| frame bottom | 28 | frame pad − 12: the space below the lowest box inside the frame |
| gate | 8 | a line crosses a frame border straight, from 8 above to 8 below it |
| growth | min(40, 2 × max(0, n − 8)) | extra space for n lines that cross a frame border |

# The rows

The rows use only the boxes of now and the lines of now.

## The rank of a code part

1. Take the boxes of now with the band `code`, sorted by part. For each,
   take its targets: the parts of the band `code` that it uses through a
   line of now, sorted by part.
2. Visit each part in that order. To visit a part P:
   1. If P is done, return its rank.
   2. If P is being visited, return −1. The line that closes a cycle does
      not count for the ranks.
   3. Mark P as being visited. Let r = 0. For each target T in order,
      r = max(r, visit(T) + 1).
   4. Mark P as done, set its rank to r, and return r.
3. Let top = the highest rank, or 0 when there is no code part.
4. Each code part that no code part uses through a line of now (also a
   line that closes a cycle) gets the rank top. These are the apps and the
   tools.

A part that uses no other code part of the level has rank 0. A part is one
rank above the highest part that it uses (D92). Each box that is not a code
part has rank 0.

## The order of the rows

1. Make a list of row groups from top to bottom:
   1. the boxes of the band `uses-level`, sorted by part;
   2. when a part is open: the box of the open part, alone;
   3. the code parts of rank top, sorted by part;
   4. the middle groups, in the order of step 2, from the highest to the
      lowest;
   5. the boxes of the band `store`, sorted by part (D92);
   6. the boxes of the band `used-by-level`, sorted by part.
2. The middle groups: for l = 0, 1, … while l < top, let A = the code
   parts of rank l, and B = the code parts of rank l + 1 when l + 1 < top,
   else nothing. When B is not empty and |A| + |B| ≤ the most boxes of a row (step 3), the group is A then
   B, each sorted by part, and l moves on by 2. Else the group is A, and l
   moves on by 1. Two thin ranks next to each other share one row; this
   keeps the picture low.
3. Cut each group into rows of at most 6 boxes, in the order of the group:
   the first 6, the next 6, and so on. A level with more than 40 boxes of
   now (the outside boxes count, the box of the open part does not) has
   wider rows. Its **most boxes of a row** is the number n from 6 up that
   makes the larger of 2 × width and 3 × height smallest; the first such n
   counts. Width = 238 × n. Height = 150 × the rows of the groups 2b to 5b
   + 108 × the rows of the groups 1 and 6, with the middle groups and the
   rows that n gives. So the picture fills a window of 3 to 2. Reason: a
   folder of a website can have 80 to 150 files in many thin ranks, and
   rows of 6 make one tall column in which nothing can be read (D239,
   D244). In the change view, the rows of that view only are as wide as
   the widest row of now, and at least 6.
4. Remove the empty rows.

From `0.1.0-alpha.7` a job has the band `job`: the group 2b, after the
box of the open part and before the code parts of rank top; and group 5
holds the boxes with the role `data`, then a new group 5b the boxes with
the role `outside` ([21d](/spec/21d-services-view.md), D284). A picture
with no job and no outside service keeps its rows.

So a part is above the parts that it uses, the data stores are in the last
row of the level, and the related outside parts are above and below the
level (D92). A line between two parts of one row happens only when two
ranks share a row, or in a cycle.

# Placing the rows

This procedure places a list of rows. "The order in a row" uses it on the
rows of now with the lines of now. The final places use it on all rows
with all lines.

Let the size of a box be its size from the table. The width of a list of
boxes is the sum of their widths plus 34 × (number of boxes − 1). In each
row, the **centred boxes** are its boxes of now; when the row has no box
of now, all its boxes. The **tail** of a row is the boxes of the change
view only after its centred boxes, and t = the sum of (34 + width) of the
boxes of the tail (0 when it has no tail).

1. The need of a row is: for the row of the open part, 14 + 204 + 80 + 40 =
   338; else the width of its centred boxes + 2 × t, + 2 × 40 when a part
   is open and the row has the band `code` or `store`.
2. The width W of the picture is the highest need + 2 × 30.
3. Place the rows from the top. Let y = 30. For each row: add its extra
   space (below) to y; the row has y and the height of its boxes (all boxes
   of one row have the same size); the first box has x = (W − width of the
   centred boxes) / 2, and each next box has x = the right side of the box
   before it + 34; then y = y + height of the row + 54.
4. The height of the picture is the y after the last row − 54 + 30.

So all rows are centred on one line, x = W / 2. The centred boxes of a row
are centred on it, and the tail goes on at the right.

## The extra space next to the frame

When a part is open, these rows get extra space above them. Let u = the
number of the lines of the procedure from a box of the band `uses-level`,
and d = the number of its lines to a box of the band `used-by-level`.

1. The row of the open part, when a row is above it: 14 + 16 + growth(u).
   This is the border of the frame, its gate, and the space for the lines.
2. The first row after the row of the open part, when u > 0: growth(u).
   The lines turn there, past the box of the open part.
3. The first row of the band `used-by-level`, when it is not the first
   row: 28 + 16 + growth(d). This replaces the value of rule 2 when both
   apply.
4. Each other row: 0.

# The order in a row

The rows keep their boxes. Only the order inside a row changes. This puts a
box near the boxes that it has lines with.

1. The neighbours of a box are the other end of each line of now that it
   has, one time for each line, in the order of the lines.
2. Place the rows of now. Then do 12 sweeps. Sweep 0 takes the rows from
   the top to the bottom, sweep 1 from the bottom to the top, and so on.
3. For each row R of a sweep, in turn:
   1. For each box N of R, its key is the average of the x of the centre
      of its neighbours that are in a different row. Add them in the order
      of step 1, then divide by their number. When it has no such
      neighbour, its key is the x of its own centre.
   2. Sort the boxes of R by rank, the highest first; then by key, the
      lowest first; then by part.
   3. Place all rows again before the next row of the sweep. So a key uses
      the newest places.
4. After the 12 sweeps, the order of the rows of now is final.

In a row with two ranks, the higher rank is at the left. So a part that
uses a part of the same row is normally at its left.

# The boxes of the change view only

Then the boxes of the change view only are added, sorted by part:

1. A removed box of the band `code` or `store` goes in rows of its own,
   directly after the rows of the band `store` (or after the last row of
   the band `code` when there is no data store, else after the row of the
   open part), cut into rows of at most 6. These are the **removed rows**.
   They are inside the frame of an open part (D135).
2. An outside box of the change view only goes after the boxes of now of
   its band: at the end of the last row of that band, until that row has 6
   boxes; then in new rows of that band, of at most 6, directly after it.
   When the band has no row, its new rows go where the band goes in "The
   order of the rows". The boxes of now of that row keep their order.
3. Number all rows from 0, top to bottom.
4. Place all rows with all lines. Then put in order each row that holds
   only boxes of the change view only: the same 12 sweeps, on these rows
   only, with the other end of each line (removed or not) as the
   neighbours. The other rows do not change. A tail keeps the order of
   step 2.
5. Place all rows with all lines again. These are the final places.

# The frame and the box of the open part

**From `0.1.0-alpha.6`** (D257), the **head** of [The folder map: the layout](/spec/20b-folder-pictures.md) takes the place of the box of the open part, with each rule of this section for that box, and its own size (28 points high, its width from its text); the path row is row 0 of each picture, and the first picture has a frame too. The output has `head` and `path` in place of `openPart`, and the route `contains`.

The open part stays visible on top of its level. A frame goes around the
parts of the level. The box of the open part is at the top left of the
frame, with the same content as on the level above. The related outside
parts are outside the frame (D95). Only the open part has a frame.

The parts inside are the boxes of the band `code` or `store`, of now and
removed. The final places give:

1. When there is a part inside: x0 = the lowest x of a part inside − 40,
   x1 = the highest right side of a part inside + 40, and the bottom of
   the frame is B = the highest bottom of a part inside + 28.
2. With no part inside: x0 = x1 = 0, and B = the bottom of the box of the
   open part + 40.
3. The bottom of the frame of now, Bnow, is the same value from the boxes
   of now inside only, and the bottom of the box of the open part + 40
   when there is no such box.
4. The width of the frame is max(x1 − x0, 338). Its x is
   (W − width of the frame) / 2.
5. The box of the open part has x = the x of the frame + 14, and the y of
   its row. Before this step, it is placed as each other box.
6. The y of the frame is the y of the box of the open part − 14. Its
   height is B − that y. Its height of now is Bnow − that y.

The change view draws the frame with its height. The structure view and
the impact view draw it with its height of now, so the frame ends below
the parts of now. With no removed row, the two heights are equal.

A line that crosses a row inside the frame stays inside the frame, away
from its sides. These rows (the row of the open part, each row of the
band `code` or `store`, and the removed rows) have the limits
[x of the frame + 40 − 17, x of the frame + width of the frame − 40 + 17]
(see [The places: lines](/spec/08b-places-lines.md)).

# The places of now

The rows of the change view only (a removed row, a row of outside boxes
whose lines are all removed) take room in the places of step 3. In the
structure view and the impact view that room was empty: a removed row
left a band between the bottom of now of the frame and the outside row
under it, and the fit made the picture smaller for it (D271). So the core
also calculates the places of now of a level that has a box of the change
view only:

1. Take the final rows of step 3, with only the boxes of now, and leave
   out each row that is then empty. The order in each row does not
   change.
2. Place these rows with the lines of now, in a picture of the width W of
   step 3. A box of now has the same x as in step 3, because a row centres
   its boxes of now; only the y of the rows changes.
3. Calculate the frame and the routes of the lines of now from these
   places, with the same rules. A line of now with an end that moves
   takes this route. Each other line keeps its route of step 3: its two
   boxes do not move, and it stays between them. So a page holds only the
   routes that change (12g, D261).

So the gap between the frame and an outside row under it is the gap
between the path row and the frame. The output has these places as
`now` only when a box of now, a line of now, the frame of now, the head
or the line "contains" has another place than in step 3. Its `lines` have
the order of `lines`: a removed line keeps its route of step 3, which
these two views never draw. `now` has no `now`. A snapshot holds the
places of now as the picture of the level, and the ones of step 3 as its
picture `change`, with each value one time ([The snapshot](/spec/14a-sharing.md),
"The levels"; D271, D1096).

# The picture of a request and the quiet boxes

The level of an App with a request has the places of
[33a](/spec/33a-request-map.md) and [33b](/spec/33b-request-map-work.md): frames in frames and columns from left to
right. Each other level keeps the places of this file. The first picture of
a repository and of an App then has one block more: the quiet boxes of the
top folders with no box of their own (D759). The block stands at the right of
the boxes, inside the frame, and no box and no line moves because of it.

# Each level and each view

- The core calculates the places of level 1 and of each part that has parts
  inside. Level 1 always has places, also when the page opens a part at
  home (D42, D109).
- The places do not depend on the card, on its size or on the size of the
  window. The parts do not move when the card opens or closes (D96).
- The fit of the picture in the window, the size of the picture and the move are the work
  of the page (see [The interactive page: the map of a level](/spec/12b-page-map.md)).

# The output

The places of one level. The page draws this data, and a snapshot holds
it. Each `x`, `y` is rounded to one decimal; `width` and `height` of the
picture are rounded up to an integer (see
[The places: lines](/spec/08b-places-lines.md) for the rounding and the
text form).

```text
LevelPlaces {
  open:     StableName | null
  width:    integer            // the picture
  height:   integer
  rowCount: integer            // all rows, the row of the open part included
  frame:    { x, y, width, height, heightNow } | null
  openPart: { part, x, y, width, height } | null
  boxes:    [BoxPlace]
  lines:    [LinePlace]
  now:      LevelPlaces        // only when the places of now are different
}
BoxPlace  { part, band, removed, changeOnly, row, x, y, width, height }
LinePlace { from, to, removed, path, arrow: { x, y, direction } }
```

These keys are there only with a value (33b, D770):

```text
LevelPlaces { rows: [{ part, text, note?, more?, x, y, width }],
              request: { path, arrow, word: { text, x, y },
                         others?: [{ part, path, arrow, word }] },
              quiet: { width, boxes: [[path, x, y, inside?]] } }
BoxPlace    { look: "frame" | "large" | "small", name, text }
LinePlace   { word: { text, x, y }, quiet: true }
```

The first picture of a repository ([33j](/spec/33j-repository-picture.md)) also has
`groups: [{ text, x, y, width, height }]`: the quiet frames around the libraries
and around the services, each with its head. They are no parts.

A picture of [33c](/spec/33c-request-map-rust.md) also has these keys:

```text
LevelPlaces { flow: { shared: [{ path, arrows, word }],
                      captions: [{ text, x, y }], summary } }
BoxPlace    { kind, aside? }
```

In such a picture, a quiet line to or from a helper that `+N more` hides has the
empty text as its `path`: the line has no route. The card still names the
relation. The page draws no such line and never measures it (D1016).

- `shared` are the lines that several boxes share, each with its arrow heads.
  The real pairs are in `lines`, and each one is `quiet`.
- `captions` are the words above the helpers. `summary` is the line of counts
  at the bottom of the page.
- `kind` is the word above the name, and `aside` has the words `for ...`.
  Each line of `text` is one line of the box.
- A box with no part has the name of its folder (`dir:src/text`) or of its
  file (`file:src/main.rs`).

- `rows` are the files and folders of a frame with no box of their own, and
  `+N more` (`more`).
- `name` and `text` are the name in the frame and the line of facts.
- `quiet` of a line: it shows only when a person selects one of its ends
  (D775, D779). `quiet` of a level: the quiet boxes; `inside` is there when
  the row of the folder has no reason (D773).

- `row` counts from 0 at the top, over all rows. The box of the open part
  is in `openPart`, not in `boxes`, and it has a row of its own.
- `frame.height` is the height of the frame; `frame.heightNow` is its
  height of now. The structure view and the impact view draw
  `heightNow`, or the frame of `now`; the change view draws `height`.
- `now` holds the places of now ("The places of now", D271). A level with
  no `now` draws the same places in the three views.
- `boxes` are in order of `row`, then `x`. `lines` are in order of `from`,
  then `to`.
- `direction` is `down`, `up` or `right`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D38 | The boxes of now and the boxes of the change view; The boxes of the change view only; The frame |
| D42, D109 | Each level and each view |
| D50 | The input |
| D69 | The boxes of now and the boxes of the change view |
| D91 | The introduction |
| D92 | The boxes of now; The rows; The boxes of the change view only |
| D271 | The boxes of now and the boxes of the change view; The places of now; The output |
| D95 | The frame and the box of the open part |
| D96 | Each level and each view |
| D135 | The boxes of now and the boxes of the change view; The boxes of the change view only |

# Related

- [The places: lines](/spec/08b-places-lines.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The committed map: pictures](/spec/09b-committed-map-pictures.md)
- [The interactive page: the map of a level](/spec/12b-page-map.md)
- [The stable names](/spec/02d-stable-names.md)
