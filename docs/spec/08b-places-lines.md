---
type: Spec
title: "ikarita v0 spec — the places: lines"
description: "Specifies the route of each line in the picture of one level, the text form of the numbers, the rules that make the places the same on each computer, the examples and the tests of the places."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T07:56:39+09:00" }
---

This file specifies the route of each line in the picture of one level, the
text form of the numbers, the rules that make the places the same on each
computer, and the tests. [The places: boxes and rows](/spec/08a-places-rows.md)
gives the input, the sizes, the rows, the place of each box and the output.
The words "box of now", "line of now", "box of the change view only",
"rank", "band", "frame" and "limits" have the meaning of that file.

A relation is a thin line with an arrow head at the used part (D93). This
file gives only its geometry. The colour, the strength, the dash of an
approximate line and the signs of a new or removed line are in
[The interactive page: the map of a level](/spec/12b-page-map.md). The lines go through
the space between the boxes (D92).

# The parts of a route

The core routes all lines of the level, the lines of now and the removed
lines, one time, after all boxes have their places. Each line has one route
in all three views. The lines are taken in their order: by `from`, then by
`to`.

- The **upper box** U of a line is the end in the row with the lower
  number; the **lower box** L is the other end. When both ends are in one
  row, U is `from`.
- The line goes **down** when `from` is in a row above `to`, and **up**
  when `from` is in a row below `to`.
- The centre of a box is x + width / 2.
- A **port** is the point where a line meets a box, on its top side or on
  its bottom side.
- A **pass** is the place where a line crosses one row between U and L.
- A **gate** is the place where a line crosses a border of the frame.

# A line in one row

## To the next box

When `to` is the next box at the right of `from` in the same row:

1. y = y of `from` + height / 2; x1 = right side of `from`; x2 = x of `to`.
2. The path is `M x1 y L (x2 − 7) y`.
3. The arrow is at (x2, y), direction `right`.

## To a further box (the arc)

Each other line in one row is a low arc above the row:

1. y = the top of the row. x1 = the port of `from` on its top side, x2 =
   the port of `to` on its top side (see "The ports"). The next x of the
   first port is the centre of `to`; of the second, the centre of `from`.
2. rise = 14 + min(22, 6 × c), where c = |column of `to` − column of
   `from`|. The column is the place of a box in its row, from 0.
3. The path is `M x1 y C x1 (y − rise) x2 (y − rise − 7) x2 (y − 7)`.
4. The arrow is at (x2, y), direction `down`.

# A line between rows

## The passes

For each row R strictly between the row of U and the row of L, from top to
bottom:

1. t = (y of R + height of R / 2 − bottom of U) / (y of L − bottom of U).
   The ideal x is centre(U) + (centre(L) − centre(U)) × t.
2. When the ideal x < x of the first box of R − 12, or > the right side of
   the last box of R + 12, the pass is **free**: x = the ideal x.
3. In the row of the open part, step 2 does not apply. When the ideal x ≤
   the right side of the box of the open part + 12, the pass takes space
   1: x = the right side of that box + 17. Else the pass is free. A line
   goes past the box of the open part on its right only.
4. In each other row, the spaces are numbered from 0: space 0 is at
   x of the first box − 17; space k (k = 1 to n − 1) is at x of box k − 17;
   space n is at the right side of the last box + 17 (17 is half of the
   gap x). The pass takes the
   space nearest to the ideal x. On equal distance, the lowest number.
5. A free pass in a row with limits takes x = min(high limit,
   max(low limit, x)). So a line stays inside the frame.

6. The frame of an open folder (D839) that holds the row R, for a line with
   no end in this folder, is one pass for all its rows, from the top of the
   frame to its bottom (D866). When the ideal x < x of the frame − 17, or >
   the right side of the frame + 17, the pass is free. Else it takes space 0
   (x of the frame − 17) or space 1 (the right side + 17), the nearest one.
   So no line goes through a folder that it does not use, or under its name.

## The gates

When a part is open, the frame has two or three borders across the
picture: its top at the y of the frame, its bottom of now at y + height of
now, and its bottom at y + height. When the two heights are equal, they
are one border.

1. A line crosses a border at the height b when the bottom of U ≤ b and
   the y of L ≥ b. It has one gate at each border that it crosses. So a
   line is right with each of the two heights of the frame.
2. The passes and the gates are in order of their y.
3. The first x of a gate at the top is the x of the pass or gate after it,
   else the centre of L. The first x of a gate at a bottom is the x of the
   pass or gate before it, else the centre of U. These values are taken
   before the spread below, and only the ports use them.

## Lines side by side in one space

1. Put each pass that took a space in a group with the other passes of the
   same row and the same space.
2. Sort each group by the ideal x, the lowest first; on equal values, by
   the order of the lines.
3. step = min(3.2, 24 / n), where n is the size of the group.
4. The pass number k of the group (from 0) moves by (k − (n − 1) / 2) ×
   step.

Free passes and gates do not move.

## The ports

1. For each line between rows, add a port on the bottom side of U, with
   the next x = the x of the first pass or gate, else the centre of L; and
   add a port on the top side of L, with the next x = the x of the last
   pass or gate, else the centre of U. The x of a pass is its x after the
   spread; the x of a gate is its first x. An arc adds its two ports on top
   sides. A line to the next box adds no port. Add the ports in the order
   of the lines; for one line, the first port first.
2. For each side of each box, sort its ports by the next x, the lowest
   first; on equal values, by the order in which they were added.
3. Port number k of n on a side has x = x of the box + width of the box ×
   (0.12 + 0.76 × (k + 0.5) / n). So the ports use the middle 76 % of the
   side, from 0.12 to 0.88, at equal steps.

## The path

1. The points: start at (x of the port of U, bottom of U). For each pass or
   gate in order: a gate at the top takes the x of the pass or gate after
   it, else the x of the port of L; a gate at a bottom takes the x of the
   point before it. Then
   add (x, y − 8) and (x, y + h + 8), where y and h are those of the row (h
   is 0 for a gate). End at (x of the port of L, y of L).
2. When the line goes down, the last point moves 7 up. When it goes up,
   the first point moves 7 down. The arrow head covers these 7 points.
3. The path starts with `M` at the first point. For each next point
   (x1, y1) after (x0, y0): when |x0 − x1| < 0.5, add `L x1 y1`; else add
   `C x0 (y0 + dy) x1 (y1 − dy) x1 y1`, with dy = (y1 − y0) × 0.5.
4. The arrow is at the used part. Down: at (x of the port of L, y of L),
   direction `down`. Up: at (x of the port of U, bottom of U), direction
   `up`.

A line goes up in a cycle, from a part to an outside part of the band
`uses-level`, and from a box of the change view only to a part above it.

A known detail: a line from a box of the band `uses-level` goes 2 points
back up between its gate at the top of the frame and its pass of the row
of the open part, because the frame inset of 14 is less than the two
halves of a gate (16). The points have the same x, so it has no visible
effect.

The page draws the arrow head with its tip at the arrow point: 7.5 long
and 8.4 wide (see [The interactive page: the map of a level](/spec/12b-page-map.md)).

# The text form

Each number of the output (the places, the frame, the path, the arrow) is
rounded to one decimal, except the width and the height of the picture.

1. Rounding to one decimal: r = round(v × 10), then the value is r / 10.
   round(x) is the integer n = floor(x) when x − floor(x) < 0.5, else
   floor(x) + 1. So a value exactly halfway goes up, also for a negative
   value: round(−2.5) = −2. Do not use a rounding that goes away from zero.
2. The width and the height of the picture are the smallest integer that is
   not less than the value.
3. The text of a rounded value: when r = 0, `0`; else a `-` when r < 0,
   then the integer |r| div 10, then, when |r| mod 10 ≠ 0, a `.` and that
   one digit. No `+`, no exponent, no leading zero other than `0.`, no
   trailing `.0`. Examples: `30`, `30.5`, `-4.2`, `0.1`, `0`.
4. A path is the commands with no space before a command letter and one
   space between two numbers: `M627.4 126C627.4 149 608 149 608 172L608 284`.
5. The output in JSON writes each number in the same form.

# Numbers and sameness

The same map always gives the same picture, byte for byte, on each
computer (D69, D92).

- The calculation uses 64-bit floating point numbers, with +, −, ×, ÷,
  min, max, the absolute value, floor and the rounding above. It uses no
  other function (no square root, no power, no trigonometry) and no fused
  multiply-add. The order of each sum is the order that this spec gives.
- The rounding happens only for the output. The calculation keeps the full
  values, also for the test |x0 − x1| < 0.5.
- Each sort has a stated key, and the stable name in byte order (or the
  order of the lines) as the last key. No sort depends on a hash order, on
  the order of the input, or on the place of a value in memory.
- No random value, no time and no size of the window enters the places.

# Examples

## Level 1 of example-shop

The input: the crates `shop-admin`, `shop-api`, `shop-cli`, `shop-core`,
`shop-notify`, `shop-store` and the Go module `tools/sync` (band `code`),
the crate `shop-legacy-export` (band `code`, removed), the data stores
`d1:shop-production` and `r2:shop-files` (band `store`). Lines: `shop-admin`,
`shop-api` and `shop-cli` use `shop-core` and `shop-store`; `shop-api`
uses `shop-notify` and `r2:shop-files`; `shop-notify` and `shop-store` use
`shop-core`; `shop-store` uses both data stores; `shop-legacy-export` uses
`shop-store` (removed).

Ranks: `shop-core` 0; `shop-notify`, `shop-store` 1; the others 2 (top).
Ranks 0 and 1 share one row. The picture is 978 × 606.

| Row | Boxes, left to right (x) | y |
| --- | --- | --- |
| 0 | `shop-admin` 30, `shop-cli` 268, `shop-api` 506, `tools/sync` 744 | 30 |
| 1 | `shop-store` 149, `shop-notify` 387, `shop-core` 625 | 180 |
| 2 | `d1:shop-production` 268, `r2:shop-files` 506 | 330 |
| 3 (removed row) | `shop-legacy-export` 387 | 480 |

Routes:

- `shop-notify` → `shop-core` (next box): `M591 228L618 228`, arrow
  (625, 228) `right`.
- `shop-store` → `shop-core` (arc over one box): `M309.1 180C309.1 154
  707.6 147 707.6 173`, arrow (707.6, 180) `down`.
- `shop-api` → `r2:shop-files` (through space 2 of row 1): `M627.4
  126C627.4 149 608 149 608 172L608 284C608 303.5 646.8 303.5 646.8 323`,
  arrow (646.8, 330) `down`.
- `shop-legacy-export` → `shop-store` (removed, in the removed row 3, up): `M199.3 283C199.3
  302.5 251 302.5 251 322L251 434C251 457 489 457 489 480`, arrow
  (199.3, 276) `up`.

## The inside of crate:shop-api

The open part is `crate:shop-api`. Band `code`: the modules `auth`,
`error`, `mcp`, `routes`, `state`. Band `used-by-level`: `crate:shop-core`,
`crate:shop-notify`, `crate:shop-store`, `r2:shop-files`. The picture is
850 × 608. The frame is x 45, y 16, 760 × 438, with the height of now
438, because no part is removed. The box of the open part is
at (59, 30).

| Row | Boxes, left to right (x) | y |
| --- | --- | --- |
| 0 | the box of the open part 59 | 30 |
| 1 | `mcp` 204, `routes` 442 | 180 |
| 2 | `auth` 85, `error` 323, `state` 561 | 330 |
| 3 | `shop-core` 30, `shop-notify` 236, `r2:shop-files` 442, `shop-store` 648 | 524 |

Row 3 has the extra space 28 + 16 + growth(5) = 44. The route of
`module:shop-api::state` → `crate:shop-store` crosses the bottom gate:
`M663 426L663 446L663 462C663 489.5 734 489.5 734 517`, arrow (734, 524)
`down`.

## A cycle

`crate:a` uses `crate:b`, and `crate:b` uses `crate:a`. The visit starts at
`crate:a`; the line `crate:b` → `crate:a` closes the cycle. Ranks: `a` 1,
`b` 0. Picture 264 × 306; `a` at (30, 30), `b` at (30, 180). Both lines
leave the bottom of `a`: `crate:a` → `crate:b` is `M93.2 126L93.2 173`,
arrow (93.2, 180) `down`; `crate:b` → `crate:a` is `M170.8 133L170.8 180`,
arrow (170.8, 126) `up`.

# Tests

**From `0.1.0-alpha.6`** (D258) the geometry of this file stays. The path boxes and the head are boxes for each rule and check of this file, the line `contains` is one more route, and a property test runs the checks on each picture of each example and on 500 generated pictures ([The folder map: the layout](/spec/20b-folder-pictures.md), "The lines").

The tests of the places use the example repositories `example-shop` and
`example-fleet` (see
[The example repositories](/spec/03b-example-repositories.md)), each level
of each, with and without a compared point, and these small cases: one
box; a cycle; a level with more than 6 parts of one rank; an open part with
no outside part; an open part with 6 outside parts of the band
`uses-level`; a removed part; a removed line between two parts of now.

Each test checks:

1. The output is the expected file, byte for byte (D77).
2. No box overlaps another box, the box of the open part or the frame
   border.
3. Each line starts and ends on the sides of its two boxes (a line to the
   next box: its start within the height of `from`, and its arrow within
   the height of `to`), and no part of a route is inside a box, also one
   of its two ends: a route meets its boxes only at its end points
   ("inside" is more than half a point from each side). The test is
   exact: each straight part of the path is clipped to the box, and each
   curve is split until each piece is clearly outside, clearly inside, or
   a straight piece shorter than 0.01; no part is tested only at samples
   (verification of the audit of M2).
4. With and without the compared point, and with a different compared
   point, the rows of now are in the same order, and each part of now has
   the same row among them and the same place in its row.
5. In the structure view, with `frame.heightNow`, no box of now is
   outside its frame, and each line that crosses that border has a gate
   there.
6. A second run gives the same bytes.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D38 | The parts of a route; Tests |
| D69 | Numbers and sameness |
| D77 | Tests |
| D92 | The introduction; Numbers and sameness |
| D93 | The introduction; The path |
| D95 | The passes; The gates |

# Related

- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The interactive page: the map of a level](/spec/12b-page-map.md)
- [The example repositories](/spec/03b-example-repositories.md)
