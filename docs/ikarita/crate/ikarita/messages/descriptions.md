---
type: Part
title: "module ikarita::messages::descriptions"
description: "The messages of the rule of the descriptions (10d, D341 to D343) and of the block of `AGENTS.md` (D340)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::descriptions`

# module `ikarita::messages::descriptions`

- Kind: module
- Code: [`src/messages/descriptions.rs`](../../../../../src/messages/descriptions.rs)

## What it does

> The messages of the rule of the descriptions (10d, D341 to D343) and
> of the block of `AGENTS.md` (D340).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/descriptions.rs:4`](../../../../../src/messages/descriptions.rs#L4)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, path in the code · [`src/messages/descriptions.rs:7`](../../../../../src/messages/descriptions.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__descriptions["module descriptions"]:::this
  crate__ikarita__messages__descriptions -.-> crate__ikarita_model
  crate__ikarita__messages__descriptions -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
