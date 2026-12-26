---
type: Part
title: "module ikarita-reader-ruby::comments"
description: "The comments of a Ruby file (29a, D595), from the tree of its parse."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::comments`

# module `ikarita-reader-ruby::comments`

- Kind: module
- Code: [`crates/reader-ruby/src/comments.rs`](../../../../crates/reader-ruby/src/comments.rs)

## What it does

> The comments of a Ruby file (29a, D595), from the tree of its parse.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-ruby/src/comments.rs:3`](../../../../crates/reader-ruby/src/comments.rs#L3)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/comments.rs:6`](../../../../crates/reader-ruby/src/comments.rs#L6)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__comments["module comments"]:::this
  crate__ikarita_reader_ruby__parse["module parse"]
  crate__ikarita_reader_ruby__comments -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__comments -.-> crate__ikarita_reader_ruby__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
