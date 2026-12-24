---
type: Part
title: "module ikarita-reader-go::parse"
description: "The parse of one Go file with `tree-sitter-go` (05a, \"Rules for the whole reader\"): a parse only, with no type-check."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::parse`

# module `ikarita-reader-go::parse`

- Kind: module
- Code: [`crates/reader-go/src/parse.rs`](../../../../crates/reader-go/src/parse.rs)

## What it does

> The parse of one Go file with `tree-sitter-go` (05a, "Rules for the
> whole reader"): a parse only, with no type-check. A file that is not
> UTF-8, or whose tree has an error, does not parse.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::address`](address.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/parse.rs:7`](../../../../crates/reader-go/src/parse.rs#L7)
- [module `ikarita-reader-go::doc`](doc.md) · approximate · `use` line · [`crates/reader-go/src/parse.rs:8`](../../../../crates/reader-go/src/parse.rs#L8)
- [module `ikarita-reader-go::env`](env.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/parse.rs:9`](../../../../crates/reader-go/src/parse.rs#L9)
- [module `ikarita-reader-go::folders`](folders.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/parse.rs:10`](../../../../crates/reader-go/src/parse.rs#L10)
- [module `ikarita-reader-go::literal`](literal.md) · approximate · `use` line · [`crates/reader-go/src/parse.rs:11`](../../../../crates/reader-go/src/parse.rs#L11)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · path in the code · [`crates/reader-go/src/parse.rs:96`](../../../../crates/reader-go/src/parse.rs#L96)
- [module `ikarita-reader-go::request`](request.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/parse.rs:12`](../../../../crates/reader-go/src/parse.rs#L12)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::address`](address.md) · approximate · `use` line · [`crates/reader-go/src/address.rs:15`](../../../../crates/reader-go/src/address.rs#L15)
- [module `ikarita-reader-go::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/child.rs:19`](../../../../crates/reader-go/src/child.rs#L19)
- [module `ikarita-reader-go::env`](env.md) · approximate · `use` line · [`crates/reader-go/src/env.rs:8`](../../../../crates/reader-go/src/env.rs#L8)
- [module `ikarita-reader-go::folders`](folders.md) · approximate · `use` line · [`crates/reader-go/src/folders.rs:11`](../../../../crates/reader-go/src/folders.rs#L11)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line · [`crates/reader-go/src/package.rs:12`](../../../../crates/reader-go/src/package.rs#L12)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/reader-go/src/patterns.rs:20`](../../../../crates/reader-go/src/patterns.rs#L20)

Indirect: 4 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
