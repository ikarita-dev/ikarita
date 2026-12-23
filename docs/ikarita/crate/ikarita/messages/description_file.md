---
type: Part
title: "module ikarita::messages::description_file"
description: "The messages of the description files and of the command `describe` (29a, 29b, 10d)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::description_file`

# module `ikarita::messages::description_file`

- Kind: module
- Code: [`src/messages/description_file.rs`](../../../../../src/messages/description_file.rs)

## What it does

> The messages of the description files and of the command `describe` (29a, 29b, 10d).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/description_file.rs:3`](../../../../../src/messages/description_file.rs#L3)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, path in the code · [`src/messages/description_file.rs:6`](../../../../../src/messages/description_file.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__description_Ufile["module description_file"]:::this
  crate__ikarita__messages__description_Ufile -.-> crate__ikarita_model
  crate__ikarita__messages__description_Ufile -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
