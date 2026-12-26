---
type: Part
title: "module ikarita::comment::different"
description: "The new and the lost URLs, and what a URL does now that it did not do before (36b), in the words of the comment."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::comment`](../comment.md) › module `ikarita::comment::different`

# module `ikarita::comment::different`

- Kind: module
- Code: [`src/comment/different.rs`](../../../../../src/comment/different.rs)

## What it does

> The new and the lost URLs, and what a URL does now that it did not do before (36b), in the words of the comment.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line, path in the code · [`src/comment/different.rs:3`](../../../../../src/comment/different.rs#L3)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/comment/different.rs:4`](../../../../../src/comment/different.rs#L4)
- [module `ikarita::comment::escape`](escape.md) · approximate · `use` line · [`src/comment/different.rs:6`](../../../../../src/comment/different.rs#L6)
- [module `ikarita::comment::lists`](lists.md) · approximate · `use` line · [`src/comment/different.rs:8`](../../../../../src/comment/different.rs#L8)
- [module `ikarita::comment::text`](text.md) · approximate · `use` line · [`src/comment/different.rs:9`](../../../../../src/comment/different.rs#L9)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita::comment::text`](text.md) · approximate · `use` line · [`src/comment/text.rs:6`](../../../../../src/comment/text.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__comment__different["module different"]:::this
  crate__ikarita__comment__escape["module escape"]
  crate__ikarita__comment__lists["module lists"]
  crate__ikarita__comment__text["module text"]
  crate__ikarita__comment__different -.-> crate__ikarita_core
  crate__ikarita__comment__different -.-> crate__ikarita_model
  crate__ikarita__comment__different -.-> crate__ikarita__comment__escape
  crate__ikarita__comment__different -.-> crate__ikarita__comment__lists
  crate__ikarita__comment__different -.-> crate__ikarita__comment__text
  crate__ikarita__comment__text -.-> crate__ikarita__comment__different
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
