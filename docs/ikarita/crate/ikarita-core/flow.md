---
type: Part
title: "module ikarita-core::flow"
description: "The picture of a request in an App whose folders have no fixed names (33c, 33d): the folders of `src/` by what a request reaches in them, with one shared line for each relation that several of them have."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::flow`

# module `ikarita-core::flow`

- Kind: module
- Code: [`crates/core/src/flow.rs`](../../../../crates/core/src/flow.rs)

## What it does

> The picture of a request in an App whose folders have no fixed names
> (33c, 33d): the folders of `src/` by what a request reaches in them, with
> one shared line for each relation that several of them have.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 16 relations of parts inside · [`crates/core/src/flow.rs:30`](../../../../crates/core/src/flow.rs#L30)
- [module `ikarita-core::build`](build.md) · approximate · 1 relation of a part inside · [`crates/core/src/flow/level.rs:12`](../../../../crates/core/src/flow/level.rs#L12)
- [module `ikarita-core::folder_parts`](folder_parts.md) · approximate · 1 relation of a part inside · [`crates/core/src/flow/browser.rs:9`](../../../../crates/core/src/flow/browser.rs#L9)
- [module `ikarita-core::levels`](levels.md) · approximate · 6 relations of parts inside · [`crates/core/src/flow/around.rs:10`](../../../../crates/core/src/flow/around.rs#L10)
- [module `ikarita-core::places`](places.md) · approximate · 4 relations of parts inside · [`crates/core/src/flow/around.rs:11`](../../../../crates/core/src/flow/around.rs#L11)
- [module `ikarita-core::request`](request.md) · approximate · `use` line, and 13 relations of parts inside · [`crates/core/src/flow.rs:32`](../../../../crates/core/src/flow.rs#L32)
- [module `ikarita-core::run`](run.md) · approximate · 2 relations of parts inside · [`crates/core/src/flow/apps.rs:11`](../../../../crates/core/src/flow/apps.rs#L11)
- [module `ikarita-core::tree`](tree.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/flow.rs:33`](../../../../crates/core/src/flow.rs#L33)

Indirect: 25 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:17`](../../../../crates/core/src/build.rs#L17)
- [module `ikarita-core::change`](change.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/change.rs:16`](../../../../crates/core/src/change.rs#L16)
- [module `ikarita-core::impact`](impact.md) · approximate · `use` line · [`crates/core/src/impact.rs:10`](../../../../crates/core/src/impact.rs#L10)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/levels.rs:17`](../../../../crates/core/src/levels.rs#L17)
- [module `ikarita-core::places`](places.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/places.rs:30`](../../../../crates/core/src/places.rs#L30)
- [module `ikarita-core::request`](request.md) · approximate · 9 relations of parts inside · [`crates/core/src/request/data.rs:12`](../../../../crates/core/src/request/data.rs#L12)

Indirect: 23 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 20 parts inside, 8 related parts outside and 92 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::flow::apps`](flow/apps.md) · The Apps whose picture comes from the steps of their reader (33c). · uses 6, used by 0
- [module `ikarita-core::flow::around`](flow/around.md) · The places around `src/`: the quiet boxes at the right, and the stores and the services below. · uses 5, used by 0

### Row 2

- [module `ikarita-core::flow::facts`](flow/facts.md) · The flow of each App from the steps of its reader (33c): what the requests reach in each folder and file of `src/`. · uses 13, used by 1
- [module `ikarita-core::flow::lines`](flow/lines.md) · The shared lines of a flow (33c, D833): one line from the way in to each box that answers, and one between the boxes that answer and the ones that are asked for data. · uses 6, used by 1

### Row 3

- [module `ikarita-core::flow::boxes`](flow/boxes.md) · The boxes of `src/` (33c): the column of each folder and file from what a request reaches in it, and its words. · uses 4, used by 2
- [module `ikarita-core::flow::ends`](flow/ends.md) · The boxes at the two ends of a relation: a relation of a part inside a folder is a relation of the box of this folder (33c, 33d). · uses 4, used by 2
- [module `ikarita-core::flow::module`](flow/module.md) · What only a module has (33e, "The picture"): its code is in the folder of its manifest and in several folders below, with no `src/`. · uses 6, used by 1
- [module `ikarita-core::flow::outside`](flow/outside.md) · The words of the boxes outside an App (33c): what the App does with a service, and what a request can reach in the database. · uses 3, used by 2
- [module `ikarita-core::flow::places`](flow/places.md) · The places of a flow in the form of each level (33d, "The core"): the page only draws them. · uses 7, used by 2
- [module `ikarita-core::flow::roads`](flow/roads.md) · The way of each line of a flow: through the lanes beside the columns, so that no line passes a box. · uses 3, used by 2

### Row 4

- [module `ikarita-core::flow::layout`](flow/layout.md) · The places of a flow (33c, "The form"): `src/` with its three columns, the pages with the files for the browser at the right, the quiet boxes, and the stores and the services below. · uses 7, used by 5
- [module `ikarita-core::flow::level`](flow/level.md) · The level of an App with a flow (33c): its boxes, and the lines between them. · uses 7, used by 1
- [module `ikarita-core::flow::pages`](flow/pages.md) · The folder of the pages with its rows (33c). · uses 2, used by 2
- [module `ikarita-core::flow::ways`](flow/ways.md) · Finds where a request comes in: the files that put addresses into an app that a program starts, each with its own URLs and the way in that it starts too. · uses 4, used by 2

### Row 5

- [module `ikarita-core::flow::asks`](flow/asks.md) · Who asks whom in `src/` (33c, D834): from the steps of the requests, not from the `use` lines. · uses 2, used by 4
- [module `ikarita-core::flow::browser`](flow/browser.md) · Finds the folders of scripts, styles and pictures that a request picture shows beside the pages. · uses 3, used by 1
- [module `ikarita-core::flow::more`](flow/more.md) · The helpers that the picture has room for (33c): the ones that the most parts use, then `+N more`. · uses 3, used by 1
- [module `ikarita-core::flow::pairs`](flow/pairs.md) · The two columns of the helpers (33c): the most used one is at the left, the next one at its right. · uses 3, used by 1
- [module `ikarita-core::flow::source`](flow/source.md) · The folder of the code of an App, and the box that holds each path in it: `src/`, or the folder of a module whose code is in several folders. · uses 1, used by 9
- [module `ikarita-core::flow::texts`](flow/texts.md) · The words on the boxes of a flow (33c, "The form"). · uses 2, used by 6
