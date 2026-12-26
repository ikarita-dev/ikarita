---
type: Part
title: "module ikarita::description_file::conflict"
description: "Finds the conflict marks of git in the files of a repository, because a file with them can hide parts of the map."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::description_file`](../description_file.md) › module `ikarita::description_file::conflict`

# module `ikarita::description_file::conflict`

- Kind: module
- Code: [`src/description_file/conflict.rs`](../../../../../src/description_file/conflict.rs)

## What it does

The description file:

> Finds the conflict marks of git in the files of a repository, because a file with them can hide parts of the map.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 05ae807.

The doc comment:

> The conflict marks of git in the files of a tree (29a, D985): some parsers read such a file with no error, and the parts of one side go from the map.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/description_file/conflict.rs:5`](../../../../../src/description_file/conflict.rs#L5)

## Used by

- [module `ikarita::description_file::keep`](keep.md) · approximate · `use` line · [`src/description_file/keep.rs:10`](../../../../../src/description_file/keep.rs#L10)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__description_Ufile__conflict["module conflict"]:::this
  crate__ikarita__description_Ufile__keep["module keep"]
  crate__ikarita__description_Ufile__conflict -.-> crate__ikarita_model
  crate__ikarita__description_Ufile__keep -.-> crate__ikarita__description_Ufile__conflict
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
