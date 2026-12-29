---
type: Part
title: "module ikarita-core::touched"
description: "What a change of files touches, for a person who reads a pull request (37a): the changed parts, the URLs that use each one, and the URLs to check first."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::touched`

# module `ikarita-core::touched`

- Kind: module
- Code: [`crates/core/src/touched.rs`](../../../../crates/core/src/touched.rs)

## What it does

> What a change of files touches, for a person who reads a pull request (37a): the changed parts, the URLs that use each one, and the URLs to check first.
>
> It works for each reader that gives the steps of a request: nothing here
> knows a language or a framework.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/core/src/touched.rs:8`](../../../../crates/core/src/touched.rs#L8)
- [module `ikarita-core::build`](build.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/touched.rs:10`](../../../../crates/core/src/touched.rs#L10)
- [module `ikarita-core::differs`](differs.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/touched.rs:11`](../../../../crates/core/src/touched.rs#L11)
- [module `ikarita-core::pages`](pages.md) · approximate · 1 relation of a part inside · [`crates/core/src/touched/parts.rs:11`](../../../../crates/core/src/touched/parts.rs#L11)
- [module `ikarita-core::reach`](reach.md) · approximate · 2 relations of parts inside · [`crates/core/src/touched/parts.rs:12`](../../../../crates/core/src/touched/parts.rs#L12)
- [module `ikarita-core::request`](request.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/touched.rs:12`](../../../../crates/core/src/touched.rs#L12)

Indirect: 33 more parts, through the parts above.

## Used by

- [crate `ikarita`](../ikarita.md) · approximate · 1 relation of a part inside · [`src/commands/comment.rs:8`](../../../../src/commands/comment.rs#L8)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 6 related parts outside and 12 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::touched::parts`](touched/parts.md) · The changed parts (D1043): each changed file that counts, in the part that holds it, and the URLs that use it. · uses 7, used by 0

### Row 2

- [module `ikarita-core::touched::files`](touched/files.md) · Which changed files count for the reader of a pull request (D1043): not a test, not a document and not a manifest. · uses 0, used by 1
- [module `ikarita-core::touched::urls`](touched/urls.md) · The URLs of a map by their numbers (33b): one URL is an App and a path, and its methods are together. · uses 5, used by 1
