---
type: Part
title: "module ikarita-reader-js::parse"
description: "The parse of one code file with tree-sitter (19a, \"The parser\"; 19c, \"The imports that count\"): its imports with a fixed text, the first line of each kind of import that the reader cannot follow, and its file comment."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::parse`

# module `ikarita-reader-js::parse`

- Kind: module
- Code: [`crates/reader-js/src/parse.rs`](../../../../crates/reader-js/src/parse.rs)

## What it does

> The parse of one code file with tree-sitter (19a, "The parser"; 19c,
> "The imports that count"): its imports with a fixed text, the first
> line of each kind of import that the reader cannot follow, and its file
> comment. The tree is walked with a cursor, not by recursion.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::address`](address.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse.rs:9`](../../../../crates/reader-js/src/parse.rs#L9)
- [module `ikarita-reader-js::doc`](doc.md) · approximate · `use` line · [`crates/reader-js/src/parse.rs:10`](../../../../crates/reader-js/src/parse.rs#L10)
- [module `ikarita-reader-js::env`](env.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse.rs:11`](../../../../crates/reader-js/src/parse.rs#L11)
- [module `ikarita-reader-js::handlers`](handlers.md) · approximate · `use` line · [`crates/reader-js/src/parse.rs:12`](../../../../crates/reader-js/src/parse.rs#L12)
- [module `ikarita-reader-js::literal`](literal.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:353`](../../../../crates/reader-js/src/parse.rs#L353)
- [module `ikarita-reader-js::named`](named.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:68`](../../../../crates/reader-js/src/parse.rs#L68)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:157`](../../../../crates/reader-js/src/parse.rs#L157)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-js::address`](address.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-js/src/address.rs:14`](../../../../crates/reader-js/src/address.rs#L14)
- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/child.rs:15`](../../../../crates/reader-js/src/child.rs#L15)
- [module `ikarita-reader-js::component`](component.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/component/mask.rs:8`](../../../../crates/reader-js/src/component/mask.rs#L8)
- [module `ikarita-reader-js::doc`](doc.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/doc.rs:12`](../../../../crates/reader-js/src/doc.rs#L12)
- [module `ikarita-reader-js::env`](env.md) · approximate · `use` line · [`crates/reader-js/src/env.rs:8`](../../../../crates/reader-js/src/env.rs#L8)
- [module `ikarita-reader-js::handlers`](handlers.md) · approximate · `use` line · [`crates/reader-js/src/handlers.rs:10`](../../../../crates/reader-js/src/handlers.rs#L10)
- [module `ikarita-reader-js::named`](named.md) · approximate · `use` line · [`crates/reader-js/src/named.rs:9`](../../../../crates/reader-js/src/named.rs#L9)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · path in the code · [`crates/reader-js/src/packages.rs:148`](../../../../crates/reader-js/src/packages.rs#L148)

Indirect: 8 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
