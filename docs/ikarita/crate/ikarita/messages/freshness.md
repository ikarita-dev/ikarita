---
type: Part
title: "module ikarita::messages::freshness"
description: "The messages of freshness (10d, \"The messages of map and check\" for the setup, \"The messages of the hook\"; 11a, 11b, 11c), with the name of the tool from its one definition."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::freshness`

# module `ikarita::messages::freshness`

- Kind: module
- Code: [`src/messages/freshness.rs`](../../../../../src/messages/freshness.rs)

## What it does

> The messages of freshness (10d, "The messages of map and check" for
> the setup, "The messages of the hook"; 11a, 11b, 11c), with the name
> of the tool from its one definition.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/freshness.rs:5`](../../../../../src/messages/freshness.rs#L5)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/messages/freshness.rs:8`](../../../../../src/messages/freshness.rs#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__freshness["module freshness"]:::this
  crate__ikarita__messages__freshness -.-> crate__ikarita_model
  crate__ikarita__messages__freshness -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
