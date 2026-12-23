---
type: Part
title: "module ikarita-reader-js::tokens"
description: "The count of the tokens of a code file before its parse (19a, \"The limits\"): a linear scan that never counts fewer than the leaves of the tree of tree-sitter, also with the missing leaves of a recovery from an error, as in the Go reader (05a)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::tokens`

# module `ikarita-reader-js::tokens`

- Kind: module
- Code: [`crates/reader-js/src/tokens.rs`](../../../../crates/reader-js/src/tokens.rs)

## What it does

> The count of the tokens of a code file before its parse (19a, "The
> limits"): a linear scan that never counts fewer than the leaves of the
> tree of tree-sitter, also with the missing leaves of a recovery from
> an error, as in the Go reader (05a).

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/child.rs:17`](../../../../crates/reader-js/src/child.rs#L17)
- [module `ikarita-reader-js::comments`](comments.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/comments.rs:8`](../../../../crates/reader-js/src/comments.rs#L8)

Indirect: 10 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__child["module child"]
  crate__ikarita_reader_js__comments["module comments"]
  crate__ikarita_reader_js__tokens["module tokens"]:::this
  crate__ikarita_reader_js__child -.-> crate__ikarita_reader_js__tokens
  crate__ikarita_reader_js__comments -.-> crate__ikarita_reader_js__tokens
  classDef this stroke-width:3px
```
