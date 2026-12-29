---
type: Part
title: "module ikarita-core::served"
description: "The join of the website that a Worker serves (19d, \"The join\"; D225): each fact `served-folder` of a reader has two paths, and the core finds the two parts by their folders."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::served`

# module `ikarita-core::served`

- Kind: module
- Code: [`crates/core/src/served.rs`](../../../../crates/core/src/served.rs)

## What it does

> The join of the website that a Worker serves (19d, "The join"; D225):
> each fact `served-folder` of a reader has two paths, and the core finds
> the two parts by their folders. The fact is exact, or approximate
> (`served-folder-above`) when the folder is not in the tree and the
> website above it contains another website.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/served.rs:10`](../../../../crates/core/src/served.rs#L10)
- [module `ikarita-core::calls`](calls.md) · approximate · `use` line, path in the code · [`crates/core/src/served.rs:14`](../../../../crates/core/src/served.rs#L14)
- [module `ikarita-core::folder_parts`](folder_parts.md) · approximate · `use` line · [`crates/core/src/served.rs:15`](../../../../crates/core/src/served.rs#L15)
- [module `ikarita-core::merge`](merge.md) · approximate · `use` line · [`crates/core/src/served.rs:16`](../../../../crates/core/src/served.rs#L16)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/served.rs:17`](../../../../crates/core/src/served.rs#L17)

Indirect: 28 more parts, through the parts above.

## Used by

- [module `ikarita-core::addresses`](addresses.md) · approximate · `use` line, path in the code · [`crates/core/src/addresses.rs:15`](../../../../crates/core/src/addresses.rs#L15)
- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:29`](../../../../crates/core/src/build.rs#L29)
- [module `ikarita-core::calls`](calls.md) · approximate · `use` line, path in the code · [`crates/core/src/calls.rs:13`](../../../../crates/core/src/calls.rs#L13)
- [module `ikarita-core::folder_parts`](folder_parts.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/folder_parts.rs:15`](../../../../crates/core/src/folder_parts.rs#L15)
- [module `ikarita-core::join`](join.md) · approximate · `use` line, path in the code · [`crates/core/src/join.rs:14`](../../../../crates/core/src/join.rs#L14)
- [module `ikarita-core::not_looked_for`](not_looked_for.md) · approximate · path in the code · [`crates/core/src/not_looked_for.rs:109`](../../../../crates/core/src/not_looked_for.rs#L109)
- [module `ikarita-core::request`](request.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/data.rs:15`](../../../../crates/core/src/request/data.rs#L15)
- [module `ikarita-core::runs`](runs.md) · approximate · `use` line, path in the code · [`crates/core/src/runs.rs:12`](../../../../crates/core/src/runs.rs#L12)

Indirect: 21 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
