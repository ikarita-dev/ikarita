---
type: Part
title: "module ikarita-core::request::inside"
description: "Makes the picture of an open folder: who asks it, its files as rows, only the files outside that it uses, its tables and its services."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::inside`

# module `ikarita-core::request::inside`

- Kind: module
- Code: [`crates/core/src/request/inside.rs`](../../../../../crates/core/src/request/inside.rs)

## What it does

The description file:

> Makes the picture of an open folder: who asks it, its files as rows, only the files outside that it uses, its tables and its services.

Written by claude-code/claude-opus-5-6 on 2026-12-27, for commit b861aef. The code changed after this text.

The doc comment:

> The picture of an open folder (33i): how the work comes in, its files as
> rows, the files outside that it uses with what each one does, and the
> tables and the services below.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 19 relations of parts inside · [`crates/core/src/request/inside.rs:7`](../../../../../crates/core/src/request/inside.rs#L7)
- [module `ikarita-core::flow`](../flow.md) · approximate · 4 relations of parts inside · [`crates/core/src/request/inside/lines.rs:10`](../../../../../crates/core/src/request/inside/lines.rs#L10)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/core/src/request/inside.rs:12`](../../../../../crates/core/src/request/inside.rs#L12)
- [module `ikarita-core::places`](../places.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/inside/layout.rs:12`](../../../../../crates/core/src/request/inside/layout.rs#L12)
- [module `ikarita-core::reach`](../reach.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/inside/asks.rs:10`](../../../../../crates/core/src/request/inside/asks.rs#L10)
- [module `ikarita-core::request::changed`](changed.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`crates/core/src/request/inside.rs:9`](../../../../../crates/core/src/request/inside.rs#L9)
- [module `ikarita-core::request::folders`](folders.md) · approximate · 6 relations of parts inside · [`crates/core/src/request/inside/lines.rs:12`](../../../../../crates/core/src/request/inside/lines.rs#L12)
- [module `ikarita-core::request::items`](items.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/inside/files.rs:13`](../../../../../crates/core/src/request/inside/files.rs#L13)
- [module `ikarita-core::request::layout`](layout.md) · approximate · 2 relations of parts inside · [`crates/core/src/request/inside/columns.rs:9`](../../../../../crates/core/src/request/inside/columns.rs#L9)
- [module `ikarita-core::request::level`](level.md) · approximate · `use` line · [`crates/core/src/request/inside.rs:10`](../../../../../crates/core/src/request/inside.rs#L10)
- [module `ikarita-core::request::numbers`](numbers.md) · approximate · 11 relations of parts inside · [`crates/core/src/request/inside/crates.rs:11`](../../../../../crates/core/src/request/inside/crates.rs#L11)
- [module `ikarita-core::request::outside`](outside.md) · approximate · 3 relations of parts inside · [`crates/core/src/request/inside/layout.rs:15`](../../../../../crates/core/src/request/inside/layout.rs#L15)
- [module `ikarita-core::request::shapes`](shapes.md) · approximate · 2 relations of parts inside · [`crates/core/src/request/inside/columns.rs:10`](../../../../../crates/core/src/request/inside/columns.rs#L10)
- [module `ikarita-core::request::work`](work.md) · approximate · 4 relations of parts inside · [`crates/core/src/request/inside/asks.rs:11`](../../../../../crates/core/src/request/inside/asks.rs#L11)

Indirect: 17 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/core/src/request/drawing.rs:15`](../../../../../crates/core/src/request/drawing.rs#L15)
- [module `ikarita-core::request::level`](level.md) · approximate · `use` line · [`crates/core/src/request/level.rs:10`](../../../../../crates/core/src/request/level.rs#L10)
- [module `ikarita-core::request::repository`](repository.md) · approximate · 4 relations of parts inside · [`crates/core/src/request/repository/items.rs:14`](../../../../../crates/core/src/request/repository/items.rs#L14)

Indirect: 16 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 22 parts inside, 15 related parts outside and 113 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::request::inside::asks`](inside/asks.md) · Collects what all the files of an open folder ask: the tables, the services, and the file outside through which each one comes. · uses 4, used by 2
- [module `ikarita-core::request::inside::by_file`](inside/by_file.md) · The map with each file of a Go package as a part (33i, "Go"). · uses 4, used by 0
- [module `ikarita-core::request::inside::cards`](inside/cards.md) · Keeps each relation of the files of an open folder that its picture does not draw, so the card names it and Impact counts it. · uses 3, used by 0
- [module `ikarita-core::request::inside::columns`](inside/columns.md) · The columns of the picture with each file of a full folder (33i): the rows of the short picture keep their places, and the others come below them and in more columns. · uses 4, used by 0
- [module `ikarita-core::request::inside::joins`](inside/joins.md) · The lines of an open folder that become one line to or from the folder (33i): the ones of a box that uses many rows, or that many rows use, and the ones of a file with the routes of many files. · uses 4, used by 0
- [module `ikarita-core::request::inside::others`](inside/others.md) · The many packages of one folder that use the open one (33i, "Go"): the ones that use it the least are one box, the folder that holds them. · uses 3, used by 0

### Row 2

- [module `ikarita-core::request::inside::rows`](inside/rows.md) · Puts the files of an open folder in the order of the flow, with the ones of the folders in it while there is room. · uses 6, used by 0
- [module `ikarita-core::request::inside::stores`](inside/stores.md) · Draws the lines from an open folder to its tables, services and content, and joins the lines of many rows of one folder. · uses 7, used by 0
- [module `ikarita-core::request::inside::totals`](inside/totals.md) · The numbers in the head of an open folder (33i): its URLs and its tables. · uses 6, used by 0
- [module `ikarita-core::request::inside::used`](inside/used.md) · What a folder outside gives the open one (33i): which of its files come first, and how many of them the open one uses. · uses 3, used by 0

### Row 3

- [module `ikarita-core::request::inside::files`](inside/files.md) · Knows which files are in the open folder and which relations go in and out of it. · uses 7, used by 17

### Row 4

- [module `ikarita-core::request::inside::layout`](inside/layout.md) · Gives the places of an open folder: who asks it at the left, the folder, and what it uses at the right. · uses 9, used by 5
- [module `ikarita-core::request::inside::ways`](inside/ways.md) · Where a request comes in for an open folder of an App whose folders have no fixed names (33i, "Rust"), and the parts of such an App: a module can be a file and a folder. · uses 7, used by 2

### Row 5

- [module `ikarita-core::request::inside::jobs`](inside/jobs.md) · The schedules and the queue consumers that start work in an open folder (33i): they ask it, so they are at the left, below the request. · uses 4, used by 1
- [module `ikarita-core::request::inside::lines`](inside/lines.md) · Decides which lines of an open folder show, which word each one has, and which ones stay quiet. · uses 5, used by 7
- [module `ikarita-core::request::inside::sides`](inside/sides.md) · The height of the two sides of an open folder of a crate (33i): many folders beside it do not make the folder too small to read. · uses 4, used by 1

### Row 6

- [module `ikarita-core::request::inside::crates`](inside/crates.md) · The other crates of a workspace beside an open folder (33i, "Rust"): each one is a row, and many of them are rows of the folder that holds them. · uses 5, used by 1
- [module `ikarita-core::request::inside::outside`](inside/outside.md) · Finds who asks an open folder and which files outside it uses, and gives each one its folder. · uses 6, used by 3
- [module `ikarita-core::request::inside::package_tree`](inside/package_tree.md) · The packages of a Go app in the tree of their folders (33i, "Go"). · uses 1, used by 1
- [module `ikarita-core::request::inside::rank`](inside/rank.md) · Orders the rows of a full folder: the rows of the first picture, then URLs, then the files that ask the most, and last the ones with no word. · uses 4, used by 1
- [module `ikarita-core::request::inside::tables`](inside/tables.md) · Names on the box of a database only the tables that the files of the picture ask. · uses 8, used by 2
- [module `ikarita-core::request::inside::words`](inside/words.md) · Says in a few words what each file of a folder does: its URL, its server action, its tables, its services. · uses 7, used by 5
