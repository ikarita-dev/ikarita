---
type: Part
title: "module ikarita-core::request::repository"
description: "Makes the first picture of a repository with several Apps: the programs, the libraries that they share, and the tables and services below."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::repository`

# module `ikarita-core::request::repository`

- Kind: module
- Code: [`crates/core/src/request/repository.rs`](../../../../../crates/core/src/request/repository.rs)

## What it does

The description file:

> Makes the first picture of a repository with several Apps: the programs, the libraries that they share, and the tables and services below.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit c5b8486. The code changed after this text.

The doc comment:

> The first picture of a repository with several Apps (33j): the programs at
> the left with the ways into them, the libraries that they use at the right,
> and below them the tables and the services.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, and 6 relations of parts inside · [`crates/core/src/request/repository.rs:7`](../../../../../crates/core/src/request/repository.rs#L7)
- [module `ikarita-core::build`](../build.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/request/repository.rs:12`](../../../../../crates/core/src/request/repository.rs#L12)
- [module `ikarita-core::flow`](../flow.md) · approximate · 2 relations of parts inside · [`crates/core/src/request/repository/apps.rs:10`](../../../../../crates/core/src/request/repository/apps.rs#L10)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`crates/core/src/request/repository.rs:13`](../../../../../crates/core/src/request/repository.rs#L13)
- [module `ikarita-core::places`](../places.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/repository/layout.rs:11`](../../../../../crates/core/src/request/repository/layout.rs#L11)
- [module `ikarita-core::request::changed`](changed.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/core/src/request/repository.rs:9`](../../../../../crates/core/src/request/repository.rs#L9)
- [module `ikarita-core::request::inside`](inside.md) · approximate · 4 relations of parts inside · [`crates/core/src/request/repository/items.rs:14`](../../../../../crates/core/src/request/repository/items.rs#L14)
- [module `ikarita-core::request::layout`](layout.md) · approximate · 2 relations of parts inside · [`crates/core/src/request/repository/layout.rs:14`](../../../../../crates/core/src/request/repository/layout.rs#L14)
- [module `ikarita-core::request::level`](level.md) · approximate · `use` line · [`crates/core/src/request/repository.rs:10`](../../../../../crates/core/src/request/repository.rs#L10)
- [module `ikarita-core::request::numbers`](numbers.md) · approximate · 3 relations of parts inside · [`crates/core/src/request/repository/apps.rs:13`](../../../../../crates/core/src/request/repository/apps.rs#L13)
- [module `ikarita-core::request::outside`](outside.md) · approximate · 3 relations of parts inside · [`crates/core/src/request/repository/layout.rs:15`](../../../../../crates/core/src/request/repository/layout.rs#L15)
- [module `ikarita-core::request::shapes`](shapes.md) · approximate · 2 relations of parts inside · [`crates/core/src/request/repository/layout.rs:16`](../../../../../crates/core/src/request/repository/layout.rs#L16)
- [module `ikarita-core::request::work`](work.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/repository/tables.rs:15`](../../../../../crates/core/src/request/repository/tables.rs#L15)

Indirect: 18 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/core/src/request/drawing.rs:15`](../../../../../crates/core/src/request/drawing.rs#L15)

Indirect: 18 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 13 related parts outside and 45 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::request::repository::layout`](repository/layout.md) · Gives each program, library and quiet folder its place on the first picture of a repository. · uses 10, used by 1

### Row 2

- [module `ikarita-core::request::repository::items`](repository/items.md) · Puts the Apps in the frames of their folders, in the order of their importance, and hides the last ones behind +N more. · uses 7, used by 1

### Row 3

- [module `ikarita-core::request::repository::lines`](repository/lines.md) · Joins many lines of a program into one line with a number, and keeps the lines between libraries for the cards and Impact. · uses 5, used by 2
- [module `ikarita-core::request::repository::services`](repository/services.md) · The services outside of the first picture (33j). · uses 7, used by 2

### Row 4

- [module `ikarita-core::request::repository::apps`](repository/apps.md) · Says for each App whether it is a program or a library, how the work comes into it, and what it answers or runs. · uses 6, used by 4
- [module `ikarita-core::request::repository::tables`](repository/tables.md) · Finds the tables that each App asks, for the words on the databases of the first picture. · uses 9, used by 1
