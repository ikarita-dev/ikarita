---
type: Part
title: "module ikarita::comment::escape"
description: "The words of a repository in Markdown (37a, \"The text of the repository\"): a name, a path, a URL or a description can have any sign, and another person chose it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::comment`](../comment.md) › module `ikarita::comment::escape`

# module `ikarita::comment::escape`

- Kind: module
- Code: [`src/comment/escape.rs`](../../../../../src/comment/escape.rs)

## What it does

> The words of a repository in Markdown (37a, "The text of the repository"): a name, a path, a URL or a description can have any sign, and another person chose it.
>
> It must call no person, make no link and no HTML, and break no table.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::comment::different`](different.md) · approximate · `use` line · [`src/comment/different.rs:6`](../../../../../src/comment/different.rs#L6)
- [module `ikarita::comment::table`](table.md) · approximate · `use` line · [`src/comment/table.rs:5`](../../../../../src/comment/table.rs#L5)
- [module `ikarita::comment::text`](text.md) · approximate · `use` line · [`src/comment/text.rs:7`](../../../../../src/comment/text.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__comment__different["module different"]
  crate__ikarita__comment__escape["module escape"]:::this
  crate__ikarita__comment__table["module table"]
  crate__ikarita__comment__text["module text"]
  crate__ikarita__comment__different -.-> crate__ikarita__comment__escape
  crate__ikarita__comment__table -.-> crate__ikarita__comment__escape
  crate__ikarita__comment__text -.-> crate__ikarita__comment__escape
  classDef this stroke-width:3px
```
