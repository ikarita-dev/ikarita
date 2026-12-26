---
type: Part
title: "module ikarita-reader-js::request::steps"
description: "The steps of a request from an address to each file that it uses (33g, \"The addresses to check\"): the page or the function that answers, the code around a page, the code before the routes, and each name that the code takes from another file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::request`](../request.md) › module `ikarita-reader-js::request::steps`

# module `ikarita-reader-js::request::steps`

- Kind: module
- Code: [`crates/reader-js/src/request/steps.rs`](../../../../../crates/reader-js/src/request/steps.rs)

## What it does

> The steps of a request from an address to each file that it uses (33g, "The addresses to check"): the page or the function that answers, the code around a page, the code before the routes, and each name that the code takes from another file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-js/src/request/steps.rs:5`](../../../../../crates/reader-js/src/request/steps.rs#L5)
- [module `ikarita-reader-js::apps`](../apps.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/names.rs:8`](../../../../../crates/reader-js/src/request/steps/names.rs#L8)
- [module `ikarita-reader-js::blocks`](../blocks.md) · approximate · 4 relations of parts inside · [`crates/reader-js/src/request/steps/library.rs:10`](../../../../../crates/reader-js/src/request/steps/library.rs#L10)
- [module `ikarita-reader-js::child`](../child.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/names.rs:10`](../../../../../crates/reader-js/src/request/steps/names.rs#L10)
- [module `ikarita-reader-js::clients`](../clients.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/way.rs:12`](../../../../../crates/reader-js/src/request/steps/way.rs#L12)
- [module `ikarita-reader-js::data_calls`](../data_calls.md) · approximate · 2 relations of parts inside · [`crates/reader-js/src/request/steps/links.rs:7`](../../../../../crates/reader-js/src/request/steps/links.rs#L7)
- [module `ikarita-reader-js::inner`](../inner.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/library.rs:11`](../../../../../crates/reader-js/src/request/steps/library.rs#L11)
- [module `ikarita-reader-js::kinds`](../kinds.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-js/src/request/steps.rs:7`](../../../../../crates/reader-js/src/request/steps.rs#L7)
- [module `ikarita-reader-js::loads`](../loads.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/links.rs:8`](../../../../../crates/reader-js/src/request/steps/links.rs#L8)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · 4 relations of parts inside · [`crates/reader-js/src/request/steps/library.rs:12`](../../../../../crates/reader-js/src/request/steps/library.rs#L12)
- [module `ikarita-reader-js::paths`](../paths.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-js/src/request/steps.rs:8`](../../../../../crates/reader-js/src/request/steps.rs#L8)
- [module `ikarita-reader-js::request::matcher`](matcher.md) · approximate · path in the code · [`crates/reader-js/src/request/steps.rs:238`](../../../../../crates/reader-js/src/request/steps.rs#L238)
- [module `ikarita-reader-js::request::tables`](tables.md) · approximate · path in the code · [`crates/reader-js/src/request/steps.rs:139`](../../../../../crates/reader-js/src/request/steps.rs#L139)
- [module `ikarita-reader-js::resolve`](../resolve.md) · approximate · 3 relations of parts inside · [`crates/reader-js/src/request/steps/links.rs:11`](../../../../../crates/reader-js/src/request/steps/links.rs#L11)
- [module `ikarita-reader-js::run`](../run.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/names.rs:14`](../../../../../crates/reader-js/src/request/steps/names.rs#L14)
- [module `ikarita-reader-js::scan`](../scan.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/names.rs:15`](../../../../../crates/reader-js/src/request/steps/names.rs#L15)
- [module `ikarita-reader-js::sign_in`](../sign_in.md) · approximate · 4 relations of parts inside · [`crates/reader-js/src/request/steps/library.rs:138`](../../../../../crates/reader-js/src/request/steps/library.rs#L138)
- [module `ikarita-reader-js::taken`](../taken.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/way.rs:17`](../../../../../crates/reader-js/src/request/steps/way.rs#L17)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-js::request::calls`](calls.md) · approximate · `use` line · [`crates/reader-js/src/request/calls.rs:11`](../../../../../crates/reader-js/src/request/calls.rs#L11)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 4 parts inside, 16 related parts outside and 34 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::request::steps::library`](steps/library.md) · The calls that start a sign-in or a sign-up (35c): the library runs a function of its options. · uses 7, used by 0
- [module `ikarita-reader-js::request::steps::links`](steps/links.md) · The steps from each statement to what it uses. · uses 8, used by 0
- [module `ikarita-reader-js::request::steps::way`](steps/way.md) · The facts for the way of one address (35c): the lines of each function, the function that uses a table or a service, the code with its own way that it asks, and the places where the way has a gap. · uses 9, used by 0

### Row 2

- [module `ikarita-reader-js::request::steps::names`](steps/names.md) · The names that the code of a file takes from another one, through the files that only pass them on: each step goes to the statement that declares the name. · uses 10, used by 3
