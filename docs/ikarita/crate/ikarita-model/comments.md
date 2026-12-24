---
type: Part
title: "module ikarita-model::comments"
description: "The comments of a code file (29a, \"The hash of the code\"; D595): a reader finds them with its parse, and the core leaves them out of the hash of the code, so that a comment that comes, changes or goes is no change of the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::comments`

# module `ikarita-model::comments`

- Kind: module
- Code: [`crates/model/src/comments.rs`](../../../../crates/model/src/comments.rs)

## What it does

> The comments of a code file (29a, "The hash of the code"; D595): a reader finds them with its parse, and the core leaves them out of the hash of the code, so that a comment that comes, changes or goes is no change of the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:17`](../../../../crates/model/src/boundary.rs#L17)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__comments["module comments"]:::this
  crate__ikarita_model__boundary -.-> crate__ikarita_model__comments
  classDef this stroke-width:3px
```
