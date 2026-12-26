---
type: Part
title: "module ikarita::comment::table"
description: "The table of the changed parts, the most used first (37a)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::comment`](../comment.md) › module `ikarita::comment::table`

# module `ikarita::comment::table`

- Kind: module
- Code: [`src/comment/table.rs`](../../../../../src/comment/table.rs)

## What it does

> The table of the changed parts, the most used first (37a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line, path in the code · [`src/comment/table.rs:3`](../../../../../src/comment/table.rs#L3)
- [module `ikarita::comment::escape`](escape.md) · approximate · `use` line · [`src/comment/table.rs:5`](../../../../../src/comment/table.rs#L5)
- [module `ikarita::comment::lists`](lists.md) · approximate · `use` line · [`src/comment/table.rs:7`](../../../../../src/comment/table.rs#L7)

## Used by

- [module `ikarita::comment::text`](text.md) · approximate · `use` line · [`src/comment/text.rs:10`](../../../../../src/comment/text.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita__comment__escape["module escape"]
  crate__ikarita__comment__lists["module lists"]
  crate__ikarita__comment__table["module table"]:::this
  crate__ikarita__comment__text["module text"]
  crate__ikarita__comment__table -.-> crate__ikarita_core
  crate__ikarita__comment__table -.-> crate__ikarita__comment__escape
  crate__ikarita__comment__table -.-> crate__ikarita__comment__lists
  crate__ikarita__comment__text -.-> crate__ikarita__comment__table
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
