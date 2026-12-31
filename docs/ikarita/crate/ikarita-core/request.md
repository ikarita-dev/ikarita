---
type: Part
title: "module ikarita-core::request"
description: "The picture of a request (33a, 33b): the stations of an App, the frames and the boxes of its picture, the numbers on its boxes, the words on its lines, and the places of all of them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::request`

# module `ikarita-core::request`

- Kind: module
- Code: [`crates/core/src/request.rs`](../../../../crates/core/src/request.rs)

## What it does

> The picture of a request (33a, 33b): the stations of an App, the frames
> and the boxes of its picture, the numbers on its boxes, the words on its
> lines, and the places of all of them. An App with no way in keeps the
> picture of 08a.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 52 relations of parts inside · [`crates/core/src/request.rs:35`](../../../../crates/core/src/request.rs#L35)
- [module `ikarita-core::addresses`](addresses.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/level.rs:17`](../../../../crates/core/src/request/level.rs#L17)
- [module `ikarita-core::build`](build.md) · approximate · 3 relations of parts inside · [`crates/core/src/request/repository.rs:12`](../../../../crates/core/src/request/repository.rs#L12)
- [module `ikarita-core::change`](change.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/changed.rs:8`](../../../../crates/core/src/request/changed.rs#L8)
- [module `ikarita-core::flow`](flow.md) · approximate · 10 relations of parts inside · [`crates/core/src/request/data.rs:12`](../../../../crates/core/src/request/data.rs#L12)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line, path in the code, and 30 relations of parts inside · [`crates/core/src/request.rs:37`](../../../../crates/core/src/request.rs#L37)
- [module `ikarita-core::merge`](merge.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/join.rs:11`](../../../../crates/core/src/request/join.rs#L11)
- [module `ikarita-core::places`](places.md) · approximate · 7 relations of parts inside · [`crates/core/src/request/deeper.rs:10`](../../../../crates/core/src/request/deeper.rs#L10)
- [module `ikarita-core::reach`](reach.md) · approximate · 2 relations of parts inside · [`crates/core/src/request/inside/asks.rs:10`](../../../../crates/core/src/request/inside/asks.rs#L10)
- [module `ikarita-core::run`](run.md) · approximate · 6 relations of parts inside · [`crates/core/src/request/data.rs:14`](../../../../crates/core/src/request/data.rs#L14)
- [module `ikarita-core::served`](served.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/data.rs:15`](../../../../crates/core/src/request/data.rs#L15)
- [module `ikarita-core::tree`](tree.md) · approximate · 4 relations of parts inside · [`crates/core/src/request/deeper.rs:11`](../../../../crates/core/src/request/deeper.rs#L11)

Indirect: 21 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/build.rs:25`](../../../../crates/core/src/build.rs#L25)
- [module `ikarita-core::change`](change.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/change.rs:18`](../../../../crates/core/src/change.rs#L18)
- [module `ikarita-core::differs`](differs.md) · approximate · `use` line · [`crates/core/src/differs.rs:16`](../../../../crates/core/src/differs.rs#L16)
- [module `ikarita-core::flow`](flow.md) · approximate · `use` line, and 13 relations of parts inside · [`crates/core/src/flow.rs:32`](../../../../crates/core/src/flow.rs#L32)
- [module `ikarita-core::impact`](impact.md) · approximate · `use` line, path in the code · [`crates/core/src/impact.rs:13`](../../../../crates/core/src/impact.rs#L13)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/core/src/levels.rs:18`](../../../../crates/core/src/levels.rs#L18)
- [module `ikarita-core::pages`](pages.md) · approximate · 2 relations of parts inside · [`crates/core/src/pages/request.rs:12`](../../../../crates/core/src/pages/request.rs#L12)
- [module `ikarita-core::places`](places.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/places.rs:32`](../../../../crates/core/src/places.rs#L32)
- [module `ikarita-core::reach`](reach.md) · approximate · `use` line · [`crates/core/src/reach.rs:9`](../../../../crates/core/src/reach.rs#L9)
- [module `ikarita-core::touched`](touched.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/touched.rs:12`](../../../../crates/core/src/touched.rs#L12)
- [module `ikarita-core::tree`](tree.md) · approximate · 1 relation of a part inside · [`crates/core/src/tree/reasons.rs:122`](../../../../crates/core/src/tree/reasons.rs#L122)

Indirect: 18 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 24 parts inside, 12 related parts outside and 140 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::request::alone`](request/alone.md) · Finds the services, databases and stores that an app uses with no call in the code, so that the picture of a request still shows each one. · uses 3, used by 4
- [module `ikarita-core::request::deeper`](request/deeper.md) · The pictures below an App with a request (33a, "One level deeper"): a folder outside the picture shows its complete path, and the lines to the settings show only with their box. · uses 4, used by 0
- [module `ikarita-core::request::head`](request/head.md) · The top folders of a picture (33a, D759): each folder at the top of the App, or of the repository, has a box; one with no part gets a quiet box. · uses 6, used by 0
- [module `ikarita-core::request::join`](request/join.md) · The parts of a request that two readers know together (33b): the folder of the templates goes into the folder that another reader made, and a page of another reader gets its line and its station. · uses 3, used by 0
- [module `ikarita-core::request::places`](request/places.md) · The places of the picture of a request (33b, "The core"): the page only draws them. · uses 6, used by 1

### Row 2

- [module `ikarita-core::request::data`](request/data.md) · The tables of the models and the words outside an App in the picture of a request (33f): the names on the box of the models, their number on the database, and what the App does with each service. · uses 9, used by 5
- [module `ikarita-core::request::level`](request/level.md) · The level of an App with a request (33b, "The core"): the boxes of the open folders in place of the parts directly in the App, and the lines between them. · uses 14, used by 3

### Row 3

- [module `ikarita-core::request::inside`](request/inside.md) · Makes the picture of an open folder: who asks it, its files as rows, only the files outside that it uses, its tables and its services. · uses 14, used by 3
- [module `ikarita-core::request::work`](request/work.md) · The open folder of the helpers in an App whose folders are its routes: when a closed folder such as `lib/` hides the way from the sign-in to a service, its frame shows the files of that way, then the files that ask a service. · uses 14, used by 6

### Row 4

- [module `ikarita-core::request::arrivals`](request/arrivals.md) · The lines of the request to the boxes beside the way in whose files declare URLs too, for example the plugins of an App (33a, D1074). · uses 4, used by 1
- [module `ikarita-core::request::drawing`](request/drawing.md) · One picture of a request in the work: the boxes with their places, the routes of the lines around them, and the places of the words. · uses 11, used by 3
- [module `ikarita-core::request::folders`](request/folders.md) · The frame of a folder that is its own routes: each folder and file in it as in the tree, with the URL that it answers beside its name. · uses 6, used by 3
- [module `ikarita-core::request::items`](request/items.md) · The frames and the boxes of the picture of an App (33a, "Which folders are open"): the folder of each station is open, and each part stays in its folder. · uses 6, used by 4
- [module `ikarita-core::request::repository`](request/repository.md) · Makes the first picture of a repository with several Apps: the programs, the libraries that they share, and the tables and services below. · uses 13, used by 1

### Row 5

- [module `ikarita-core::request::layout`](request/layout.md) · The places of the frames and the boxes of an App (33b, "The core"): the columns from the way in to the pages, the rows of each column, and what is inside each frame. · uses 4, used by 7
- [module `ikarita-core::request::libraries`](request/libraries.md) · The lines from a library of the repository to a service or a store that the App names and that no box of the App calls (33a, D975): the box had no line, and the library beside it did the work. · uses 5, used by 1
- [module `ikarita-core::request::numbers`](request/numbers.md) · The numbers on the boxes of a request (33a, "The three sizes of an item"): each one comes from the map data. · uses 3, used by 7
- [module `ikarita-core::request::outside`](request/outside.md) · The boxes outside the App in the picture of a request: the databases, the services, the jobs and the other Apps, below the frame of the App (33a, "The order"). · uses 4, used by 5
- [module `ikarita-core::request::router`](request/router.md) · The route of each line of the picture of a request (33b, "The lines"): on the grid, from the side of one box to the side of another, never through a box, a head or a row. · uses 1, used by 2
- [module `ikarita-core::request::words`](request/words.md) · The place of the word of each line (33b, "The lines"): beside its line, on no box, no other line and no other word. · uses 1, used by 1

### Row 6

- [module `ikarita-core::request::changed`](request/changed.md) · Shows a changed folder or file in the view Change when its frame is too full: it takes the place of one with no change, so a person sees each change and no other box moves. · uses 2, used by 6
- [module `ikarita-core::request::lines`](request/lines.md) · The lines of the picture of a request: each relation shows between the two boxes that hold its ends, and the look of each line (33a, "The words on the lines"). · uses 3, used by 3
- [module `ikarita-core::request::shapes`](request/shapes.md) · The shapes of the picture of a request in whole numbers: a grid of 12 points, so that the same map gives the same picture on each computer. · uses 0, used by 10
- [module `ikarita-core::request::urls`](request/urls.md) · The URLs of a map (33a): the number of each way in counts only the ones that its own files declare. · uses 2, used by 2
