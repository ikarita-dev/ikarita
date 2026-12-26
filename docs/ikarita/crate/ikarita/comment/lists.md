---
type: Part
title: "module ikarita::comment::lists"
description: "The lists of the comment (D1045): the first rows are open, and the others are in a closed list with a limit."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::comment`](../comment.md) › module `ikarita::comment::lists`

# module `ikarita::comment::lists`

- Kind: module
- Code: [`src/comment/lists.rs`](../../../../../src/comment/lists.rs)

## What it does

> The lists of the comment (D1045): the first rows are open, and the others are in a closed list with a limit.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::comment::different`](different.md) · approximate · `use` line · [`src/comment/different.rs:8`](../../../../../src/comment/different.rs#L8)
- [module `ikarita::comment::table`](table.md) · approximate · `use` line · [`src/comment/table.rs:7`](../../../../../src/comment/table.rs#L7)
- [module `ikarita::comment::text`](text.md) · approximate · `use` line · [`src/comment/text.rs:9`](../../../../../src/comment/text.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__comment__different["module different"]
  crate__ikarita__comment__lists["module lists"]:::this
  crate__ikarita__comment__table["module table"]
  crate__ikarita__comment__text["module text"]
  crate__ikarita__comment__different -.-> crate__ikarita__comment__lists
  crate__ikarita__comment__table -.-> crate__ikarita__comment__lists
  crate__ikarita__comment__text -.-> crate__ikarita__comment__lists
  classDef this stroke-width:3px
```
