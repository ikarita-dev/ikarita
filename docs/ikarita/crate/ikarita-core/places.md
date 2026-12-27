---
type: Part
title: "module ikarita-core::places"
description: "The places of one level (08a, 08b, D91, D92): the rows of the boxes and the order in each row, the place of each box, the frame of the open part, and the route of each line, with the text form of each number."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::places`

# module `ikarita-core::places`

- Kind: module
- Code: [`crates/core/src/places.rs`](../../../../crates/core/src/places.rs)

## What it does

> The places of one level (08a, 08b, D91, D92): the rows of the boxes and
> the order in each row, the place of each box, the frame of the open
> part, and the route of each line, with the text form of each number.
>
> The calculation uses only +, −, ×, ÷, min, max, the absolute value,
> floor and the rounding of 08b, on 64-bit floating-point numbers, in the
> order that the spec gives, so the same level gives the same bytes on
> each computer (08b, "Numbers and sameness").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/core/src/places.rs:28`](../../../../crates/core/src/places.rs#L28)
- [module `ikarita-core::flow`](flow.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/places.rs:30`](../../../../crates/core/src/places.rs#L30)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line, and 8 relations of parts inside · [`crates/core/src/places.rs:31`](../../../../crates/core/src/places.rs#L31)
- [module `ikarita-core::request`](request.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/places.rs:32`](../../../../crates/core/src/places.rs#L32)
- [module `ikarita-core::tree`](tree.md) · approximate · 1 relation of a part inside · [`crates/core/src/places/quiet.rs:8`](../../../../crates/core/src/places/quiet.rs#L8)

Indirect: 26 more parts, through the parts above.

## Used by

- [module `ikarita-core::flow`](flow.md) · approximate · 4 relations of parts inside · [`crates/core/src/flow/around.rs:11`](../../../../crates/core/src/flow/around.rs#L11)
- [module `ikarita-core::pages`](pages.md) · approximate · 1 relation of a part inside · [`crates/core/src/pages/levels.rs:15`](../../../../crates/core/src/pages/levels.rs#L15)
- [module `ikarita-core::request`](request.md) · approximate · 6 relations of parts inside · [`crates/core/src/request/deeper.rs:10`](../../../../crates/core/src/request/deeper.rs#L10)

Indirect: 25 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow["module flow"]
  crate__ikarita_core__levels["module levels"]
  crate__ikarita_core__pages["module pages"]
  crate__ikarita_core__places["module places"]:::this
  crate__ikarita_core__request["module request"]
  crate__ikarita_core__tree["module tree"]
  crate__ikarita_core__flow -.-> crate__ikarita_core__places
  crate__ikarita_core__pages -.-> crate__ikarita_core__places
  crate__ikarita_core__places -.-> crate__ikarita_model
  crate__ikarita_core__places -.-> crate__ikarita_core__flow
  crate__ikarita_core__places -.-> crate__ikarita_core__levels
  crate__ikarita_core__places -.-> crate__ikarita_core__request
  crate__ikarita_core__places -.-> crate__ikarita_core__tree
  crate__ikarita_core__request -.-> crate__ikarita_core__places
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 16 parts inside, 4 related parts outside and 50 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::places::arrow`](places/arrow.md) · The arrow head of a line (08a). · uses 0, used by 0
- [module `ikarita-core::places::checks`](places/checks.md) · The rules that the tests check on the places of a level (08b, "Tests", checks 2 to 5, and the rule of the words of a mark of 12b). · uses 3, used by 0
- [module `ikarita-core::places::frames`](places/frames.md) · The places of the frames of a picture: the one of the open part, and the quiet ones around rows. · uses 0, used by 0
- [module `ikarita-core::places::now`](places/now.md) · The places of now (08a, "The places of now"; D271): the places that the structure view and the impact view draw. · uses 6, used by 0
- [module `ikarita-core::places::of_request`](places/of_request.md) · The places that only the picture of a request has (33a): the rows of the frames, the words and the line of the request. · uses 2, used by 0
- [module `ikarita-core::places::quiet`](places/quiet.md) · The quiet boxes of the top folders that have no part in the picture (33a, D759): one block at the right in the frame, where no line passes, in the order of the list "Parts", from the top of each column. · uses 4, used by 0

### Row 2

- [module `ikarita-core::places::output`](places/output.md) · The output of the places of one level (08a, "The output"): each number rounded to one decimal, the size of the picture rounded up. · uses 8, used by 1

### Row 3

- [module `ikarita-core::places::path`](places/path.md) · The ports of the lines on the boxes and the path of each line (08b, "The ports", "The path", "To the next box", "To a further box"). · uses 4, used by 1
- [module `ikarita-core::places::routes`](places/routes.md) · The parts of the route of each line (08b): a line in one row, and for a line between rows its passes, its gates and the spread of the lines side by side in one space. · uses 5, used by 3

### Row 4

- [module `ikarita-core::places::aspect`](places/aspect.md) · The width of the rows of a picture of the page (20b, "The fit in the window"; D265). · uses 3, used by 1
- [module `ikarita-core::places::frame`](places/frame.md) · The frame and the box of the open part (08a, "The frame and the box of the open part"). · uses 3, used by 3
- [module `ikarita-core::places::holder`](places/holder.md) · The open folder at the top of a picture (33c, D839): `src/` of a crate is there one time, as a frame around its parts. · uses 5, used by 2
- [module `ikarita-core::places::layout`](places/layout.md) · Placing the rows (08a, "Placing the rows", "The extra space next to the frame") and the order in a row (08a, "The order in a row"). · uses 3, used by 7

### Row 5

- [module `ikarita-core::places::items`](places/items.md) · The input of the places (08a, "The input"): the boxes sorted by part, the lines sorted by `from`, then `to`, the boxes of now, and the rank of each code part. · uses 2, used by 9
- [module `ikarita-core::places::number`](places/number.md) · The text form of the numbers of the places (08b, "The text form"): the rounding to one decimal, the rounding up of the size of the picture, and the text of a rounded value. · uses 0, used by 2
- [module `ikarita-core::places::rows`](places/rows.md) · The rows of a level (08a, "The order of the rows") and the boxes of the change view only in them (08a, "The boxes of the change view only"). · uses 2, used by 8
