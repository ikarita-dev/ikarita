---
type: Part
title: "module ikarita-reader-js::comments"
description: "The comments of a TypeScript or JavaScript file and of a component file (29a, D595), from the tree of its parse."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::comments`

# module `ikarita-reader-js::comments`

- Kind: module
- Code: [`crates/reader-js/src/comments.rs`](../../../../crates/reader-js/src/comments.rs)

## What it does

> The comments of a TypeScript or JavaScript file and of a component file (29a, D595), from the tree of its parse.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/comments.rs:3`](../../../../crates/reader-js/src/comments.rs#L3)
- [module `ikarita-reader-js::component`](component.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/comments.rs:6`](../../../../crates/reader-js/src/comments.rs#L6)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/comments.rs:7`](../../../../crates/reader-js/src/comments.rs#L7)
- [module `ikarita-reader-js::tokens`](tokens.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/comments.rs:8`](../../../../crates/reader-js/src/comments.rs#L8)

Indirect: 8 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__comments["module comments"]:::this
  crate__ikarita_reader_js__component["module component"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__tokens["module tokens"]
  crate__ikarita_reader_js__comments -.-> crate__ikarita_model
  crate__ikarita_reader_js__comments -.-> crate__ikarita_reader_js__component
  crate__ikarita_reader_js__comments -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__comments -.-> crate__ikarita_reader_js__tokens
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
