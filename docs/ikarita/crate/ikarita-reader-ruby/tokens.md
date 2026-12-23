---
type: Part
title: "module ikarita-reader-ruby::tokens"
description: "The count of the tokens of a code file before its parse (27a, \"The limits\"; as 19a): a linear scan that never counts fewer than the leaves of the tree of tree-sitter, also with the missing leaves of a recovery from an error, as in the Go reader (05a)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::tokens`

# module `ikarita-reader-ruby::tokens`

- Kind: module
- Code: [`crates/reader-ruby/src/tokens.rs`](../../../../crates/reader-ruby/src/tokens.rs)

## What it does

> The count of the tokens of a code file before its parse (27a, "The
> limits"; as 19a): a linear scan that never counts fewer than the leaves of the
> tree of tree-sitter, also with the missing leaves of a recovery from
> an error, as in the Go reader (05a).

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/child.rs:18`](../../../../crates/reader-ruby/src/child.rs#L18)
- [module `ikarita-reader-ruby::comments`](comments.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/comments.rs:6`](../../../../crates/reader-ruby/src/comments.rs#L6)

Indirect: 17 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__child["module child"]
  crate__ikarita_reader_ruby__comments["module comments"]
  crate__ikarita_reader_ruby__tokens["module tokens"]:::this
  crate__ikarita_reader_ruby__child -.-> crate__ikarita_reader_ruby__tokens
  crate__ikarita_reader_ruby__comments -.-> crate__ikarita_reader_ruby__tokens
  classDef this stroke-width:3px
```
