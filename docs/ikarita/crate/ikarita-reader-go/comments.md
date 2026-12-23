---
type: Part
title: "module ikarita-reader-go::comments"
description: "The comments of a Go file (29a, D595), from the tree of its parse."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::comments`

# module `ikarita-reader-go::comments`

- Kind: module
- Code: [`crates/reader-go/src/comments.rs`](../../../../crates/reader-go/src/comments.rs)

## What it does

> The comments of a Go file (29a, D595), from the tree of its parse.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/comments.rs:3`](../../../../crates/reader-go/src/comments.rs#L3)
- [module `ikarita-reader-go::tokens`](tokens.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/comments.rs:6`](../../../../crates/reader-go/src/comments.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__comments["module comments"]:::this
  crate__ikarita_reader_go__tokens["module tokens"]
  crate__ikarita_reader_go__comments -.-> crate__ikarita_model
  crate__ikarita_reader_go__comments -.-> crate__ikarita_reader_go__tokens
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
