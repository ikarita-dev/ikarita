---
type: Part
title: "module ikarita-reader-rust::request"
description: "The path of a request in a Rust app (33d): the routes of axum, and the steps from each handler to the functions, the templates, the scripts and the tables that it can reach."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::request`

# module `ikarita-reader-rust::request`

- Kind: module
- Code: [`crates/reader-rust/src/request.rs`](../../../../crates/reader-rust/src/request.rs)

## What it does

> The path of a request in a Rust app (33d): the routes of axum, and the
> steps from each handler to the functions, the templates, the scripts
> and the tables that it can reach.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 14 relations of parts inside · [`crates/reader-rust/src/request.rs:10`](../../../../crates/reader-rust/src/request.rs#L10)
- [module `ikarita-reader-rust::code`](code.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/request/follow/index.rs:146`](../../../../crates/reader-rust/src/request/follow/index.rs#L146)
- [module `ikarita-reader-rust::crates`](crates.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/request.rs:26`](../../../../crates/reader-rust/src/request.rs#L26)
- [module `ikarita-reader-rust::dependencies`](dependencies.md) · approximate · `use` line · [`crates/reader-rust/src/request.rs:27`](../../../../crates/reader-rust/src/request.rs#L27)
- [module `ikarita-reader-rust::lookup`](lookup.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/request/follow/index.rs:9`](../../../../crates/reader-rust/src/request/follow/index.rs#L9)
- [module `ikarita-reader-rust::module_ids`](module_ids.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/request.rs:28`](../../../../crates/reader-rust/src/request.rs#L28)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/request.rs:29`](../../../../crates/reader-rust/src/request.rs#L29)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-rust/src/request.rs:30`](../../../../crates/reader-rust/src/request.rs#L30)
- [module `ikarita-reader-rust::source`](source.md) · approximate · 5 relations of parts inside · [`crates/reader-rust/src/request/outline/around.rs:8`](../../../../crates/reader-rust/src/request/outline/around.rs#L8)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line · [`crates/reader-rust/src/request.rs:31`](../../../../crates/reader-rust/src/request.rs#L31)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::child`](child.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/child.rs:15`](../../../../crates/reader-rust/src/child.rs#L15)
- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:92`](../../../../crates/reader-rust/src/entries.rs#L92)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line · [`crates/reader-rust/src/source.rs:16`](../../../../crates/reader-rust/src/source.rs#L16)

Indirect: 13 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 9 parts inside, 9 related parts outside and 24 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::request::not_followed`](request/not_followed.md) · What the list of the addresses of a Rust file can miss (33c): a person who reads the list must know that an address can be missing. · uses 3, used by 0
- [module `ikarita-reader-rust::request::reach`](request/reach.md) · What a request can reach from its handler (33d): the functions, and the tables and the templates of each one. · uses 3, used by 0
- [module `ikarita-reader-rust::request::templates`](request/templates.md) · The template files of askama and what they name (33d, "The templates and the scripts"): other templates, and the scripts and the styles of a static folder. · uses 1, used by 0
- [module `ikarita-reader-rust::request::way_limits`](request/way_limits.md) · What the way of an address of a Rust app does not follow (35a): the card of each address says it, also when the map found no gap. · uses 2, used by 0

### Row 2

- [module `ikarita-reader-rust::request::follow`](request/follow.md) · The way of a request through the functions (33d, "How a call is followed"): the index of the outlines, the names, the values of the steps and the routers. · uses 8, used by 2
- [module `ikarita-reader-rust::request::functions`](request/functions.md) · The functions on the way of an address, with their lines and with the name that a person knows (35a). · uses 2, used by 1

### Row 3

- [module `ikarita-reader-rust::request::outline`](request/outline.md) · The outline of one Rust file for the path of a request (33d, "Which code the reader follows"): its functions with their calls, the fields of its types, its constants with a text and its SQL texts. · uses 3, used by 2
- [module `ikarita-reader-rust::request::sql`](request/sql.md) · The tables of an SQL text (33d, "The tables"): the names that a statement reads and writes, and the tables that `CREATE TABLE` makes. · uses 1, used by 1
- [module `ikarita-reader-rust::request::words`](request/words.md) · The names of Rust, axum and the common libraries that say how a value passes (33d, "How a call is followed"). · uses 0, used by 3
