---
type: Spec
title: "ikarita v0 spec — the core: the impact"
description: "Specifies the impact of a selected part: the graph, the seeds, the walk, the marks of the boxes and the lines, the open part as the selected part, where the walk runs, and the tests."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T21:14:31+09:00" }
---

This file specifies the impact view: which boxes and lines get the marks
"uses" and "used by", direct and indirect, when the reader selects a part.
It does not specify the colours, signs and words of the marks (see
[The interactive page: the views and the marks](/spec/12c-page-views.md)), the lines of a level
(see [The core: levels](/spec/07b-core-levels.md)), or the change view
(see [The core: the change](/spec/07c-core-change.md)).

The impact view shows both directions for the selected part, "used by" and
"uses" (D47), direct in a strong colour and indirect in a light colour
(D49).

# The graph

The impact walk goes on the lines of now of the level that is shown: the
same graph as the neighbours of [The core: levels](/spec/07b-core-levels.md).
Removed boxes and removed lines are not in the impact view and not in the
graph. A selected part that has no box of now on the level (a removed
part) has no impact: no box and no line gets an impact mark.

# The seeds

- When the selected part is a box of the level (inside or outside), the
  seeds are that one part.
- When the selected part is the open part, the seeds are the parts of now
  of the level (the boxes of the bands `code` and `store`), and the open
  folder of the picture of a request (33c). They count as one part.

- In the picture of an open folder, a selected folder that stands for files
  with their own lines starts with these files too
  ([33i](/spec/33i-inside-a-folder.md), "What the picture does not draw").

# The walk

1. **Uses.** Give each seed the depth 0. In round k = 1, 2, …: each part
   that a line reaches from a part of depth k − 1, from `from` to `to`,
   and that has no depth yet, gets the depth k. Stop when a round adds no
   part. The seeds are then taken out of the result.
2. **Used by.** The same, against the lines: from `to` to `from`.
3. A part with depth 1 is **direct**. A part with depth 2 or more is
   **indirect** (D49).
4. In the picture of an open folder, the walk does not go on from a folder
   that stands for its files, except from a seed (D1097). A part with a line
   and no box is in the walk.

# The mark of a box

A box that is in one result gets the mark of that result: "uses, direct",
"uses, indirect", "used by, direct" or "used by, indirect". A box that is
in both results (a cycle of relations) gets one mark:

1. the direct one, when one of the two is direct and the other indirect;
2. else (both direct, or both indirect) "used by", because "used by" names
   the parts that can break when the selected part changes (D47).

The seeds get no impact mark. The selected box has the selected look.

The open folder of the picture of a request has its mark only when no box in
it has a direct one ([33c](/spec/33c-request-map-rust.md), D1172). The walk
always keeps the folder, also without a mark, because a way can go through it.

# The picture of the marks

When `+N more` hides the selected part or a direct neighbour of it, and the picture with
each box has it, the page shows this picture, and the marks are the ones of that picture.

On the first picture of a repository (33j), a folder stands for its Apps in the
same way as in 33i. A line that only the cards have gets no mark.

# The mark of a line

For each line of now of the level, in this order of tests:

1. both ends are seeds: no mark;
2. `from` is a seed: "uses, direct";
3. `to` is a seed: "used by, direct";
4. both ends are in the "used by" result: "used by, indirect";
5. both ends are in the "uses" result: "uses, indirect";
6. else: no mark.

# The open part

When the selected part is the open part, the walk starts from the parts
inside it, on its own level. No line joins two outside boxes, so each
marked outside box is direct. Each outside box of the level is the box of
a part that is also a box on the level above. When it has a line to or
from a part inside, it has a line to or from the open part on the level
above, in the same direction, because the same relation is behind both.
So the marks on the outside boxes are direct neighbours of the open part
on the level above, with the same direction. The card of the open part
shows all its neighbours of the level above, with its indirect counts
(`07b`). A
neighbour of the card that has no box on this level (for example a crate
whose only relation is a Cargo dependency on the open crate itself) has no
mark, because the level has no box for it. The marks and the lists of the
card never disagree.

# Where the walk runs

The script in the page runs the walk when the reader selects a part. It is
an answer to the reader, and the page already holds the lines of each
level. The tool does not calculate the impact ahead of time (D140).

Reason: the result, with its line marks, for each box of each level of
`example-fleet` is about 330 KB of JSON (measured on the data of the
prototype), more than the whole page (about 293 KB). A short form with
numbers instead of stable names is about 7 KB, but it needs a second
format, and the page must still decode it. The walk is a few rounds over
at most a few hundred lines. The rule is the same as the walk of the
neighbours in the core (`07b`).

**The reference walk for the tests.** The core crate has a reference
implementation of the walk of this file. Only the tests use it; the tool
never calls it. For each example repository, the tests write with it the
file `expected/impact.json`
([Example repositories](/spec/03b-example-repositories.md)): the impact of
each part that the page can select, on each level. The test of the page runs the script of the page on the same data and
compares its marks with this file (see
[The repository of ikarita: the tests](/spec/16b-tests-release.md)).

```text
impact.json = [ LevelImpact… ]                 // in the order of the levels of 07b
LevelImpact = { open, selected: [Impact…] }   // by `part`
Impact      = { part, boxes: [{ part, mark }], lines: [{ from, to, mark }] }
mark        = "uses-direct" | "uses-indirect" | "used-by-direct" | "used-by-indirect"
```

`selected` holds each box of now of the level (inside and outside) and
the open part (when the level has one), sorted by `part`. A removed
part has no impact, so it is not in the list. `boxes` holds each box with a mark,
sorted by `part`; `lines` each line with a mark, sorted by `from`, then
`to`. The file has the JSON form of [The map data](/spec/02c-map-data.md)
(the indent, the escapes and the line ends).

# Tests

A folder box is a box of its picture for the walk; the open folder as the selected part has its items as seeds; `expected/impact.json` has the folder pictures ([The folder map](/spec/20a-folder-map.md), D254).

The tests use the levels of `example-shop` and `example-fleet`
([Example repositories](/spec/03b-example-repositories.md)). Expected
impact on level 1 of `example-shop`:

| Selected | Uses, direct | Used by, direct | Used by, indirect |
| --- | --- | --- | --- |
| `crate:shop-store` | `shop-core`, `d1:shop-production`, `r2:shop-files` | `shop-admin`, `shop-api`, `shop-cli` | none |
| `d1:shop-production` | none | `shop-store` | `shop-admin`, `shop-api`, `shop-cli` |

For `d1:shop-production`, the line `shop-store` → `d1:shop-production` is
"used by, direct", and the lines from `shop-admin`, `shop-api` and
`shop-cli` to `shop-store` are "used by, indirect".

The tests must also cover a cycle of two modules (the tie rules; in
`example-shop`, `shop-core::order` and `shop-core::pricing`), the open
part as the selected part, a removed part as the selected part (no mark),
and a selected outside box.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D47 | The introduction; The mark of a box |
| D49 | The walk |
| D50 | The graph (the lines of a level) |
| D140 | Where the walk runs |

# Related

- [Example repositories](/spec/03b-example-repositories.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The core: the change](/spec/07c-core-change.md)
- [The interactive page: the views and the marks](/spec/12c-page-views.md)
- [The repository of ikarita: the tests](/spec/16b-tests-release.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
