---
type: Part
title: "module ikarita-reader-js::request"
description: "The path of a request in an App whose folders are its routes: the folder of the routes, the code that runs before it, the folder that asks the database, the folder of the pieces of the pages, and the tables."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::request`

# module `ikarita-reader-js::request`

- Kind: module
- Code: [`crates/reader-js/src/request.rs`](../../../../crates/reader-js/src/request.rs)

## What it does

> The path of a request in an App whose folders are its routes: the folder of the routes, the code that runs before it, the folder that asks the database, the folder of the pieces of the pages, and the tables.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 9 relations of parts inside · [`crates/reader-js/src/request.rs:6`](../../../../crates/reader-js/src/request.rs#L6)
- [module `ikarita-reader-js::address`](address.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/calls.rs:12`](../../../../crates/reader-js/src/request/calls.rs#L12)
- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/request.rs:9`](../../../../crates/reader-js/src/request.rs#L9)
- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · 5 relations of parts inside · [`crates/reader-js/src/request/calls.rs:239`](../../../../crates/reader-js/src/request/calls.rs#L239)
- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/request.rs:10`](../../../../crates/reader-js/src/request.rs#L10)
- [module `ikarita-reader-js::clients`](clients.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/way.rs:12`](../../../../crates/reader-js/src/request/steps/way.rs#L12)
- [module `ikarita-reader-js::data_calls`](data_calls.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-js/src/request.rs:11`](../../../../crates/reader-js/src/request.rs#L11)
- [module `ikarita-reader-js::entries`](entries.md) · approximate · `use` line · [`crates/reader-js/src/request.rs:12`](../../../../crates/reader-js/src/request.rs#L12)
- [module `ikarita-reader-js::inner`](inner.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/library.rs:11`](../../../../crates/reader-js/src/request/steps/library.rs#L11)
- [module `ikarita-reader-js::kinds`](kinds.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`crates/reader-js/src/request.rs:13`](../../../../crates/reader-js/src/request.rs#L13)
- [module `ikarita-reader-js::loads`](loads.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/links.rs:8`](../../../../crates/reader-js/src/request/steps/links.rs#L8)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line, and 8 relations of parts inside · [`crates/reader-js/src/request.rs:14`](../../../../crates/reader-js/src/request.rs#L14)
- [module `ikarita-reader-js::parts`](parts.md) · approximate · `use` line · [`crates/reader-js/src/request.rs:15`](../../../../crates/reader-js/src/request.rs#L15)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/reader-js/src/request.rs:16`](../../../../crates/reader-js/src/request.rs#L16)
- [module `ikarita-reader-js::prisma`](prisma.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/tables.rs:50`](../../../../crates/reader-js/src/request/tables.rs#L50)
- [module `ikarita-reader-js::resolve`](resolve.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-js/src/request.rs:17`](../../../../crates/reader-js/src/request.rs#L17)
- [module `ikarita-reader-js::run`](run.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-js/src/request.rs:18`](../../../../crates/reader-js/src/request.rs#L18)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-js/src/request.rs:19`](../../../../crates/reader-js/src/request.rs#L19)
- [module `ikarita-reader-js::sign_in`](sign_in.md) · approximate · path in the code, and 4 relations of parts inside · [`crates/reader-js/src/request.rs:65`](../../../../crates/reader-js/src/request.rs#L65)
- [module `ikarita-reader-js::taken`](taken.md) · approximate · 2 relations of parts inside · [`crates/reader-js/src/request/actions.rs:14`](../../../../crates/reader-js/src/request/actions.rs#L14)

Indirect: 26 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::facts`](facts.md) · approximate · path in the code · [`crates/reader-js/src/facts.rs:230`](../../../../crates/reader-js/src/facts.rs#L230)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 5 parts inside, 18 related parts outside and 45 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::request::actions`](request/actions.md) · The code that calls a server action of the App: a form or a component that takes the function by its name, or that a page gives it to. · uses 8, used by 0
- [module `ikarita-reader-js::request::calls`](request/calls.md) · The routes of an App that its own code calls: exact when the path is fixed and one route has that path, else approximate. · uses 6, used by 0

### Row 2

- [module `ikarita-reader-js::request::matcher`](request/matcher.md) · The routes that the code before the routes runs for: the patterns of its `matcher`, against each page and each route of the App. · uses 4, used by 1
- [module `ikarita-reader-js::request::steps`](request/steps.md) · The steps of a request from an address to each file that it uses (33g, "The addresses to check"): the page or the function that answers, the code around a page, the code before the routes, and each name that the code takes from another file. · uses 18, used by 1
- [module `ikarita-reader-js::request::tables`](request/tables.md) · The tables of the schemas of an App, and the code that asks them, also through a relation of another table. · uses 9, used by 1
