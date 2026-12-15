---
type: Part
title: "module ikarita::messages::share"
description: "The messages of `share` and `unshare` (10d, \"The messages of share and unshare\"; 14c owns when each one happens)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::share`

# module `ikarita::messages::share`

- Kind: module
- Code: [`src/messages/share.rs`](../../../../../src/messages/share.rs)

## What it does

> The messages of `share` and `unshare` (10d, "The messages of share and
> unshare"; 14c owns when each one happens).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/share.rs:4`](../../../../../src/messages/share.rs#L4)
- [crate `ikarita-share`](../../ikarita-share.md) · approximate · `use` line · [`src/messages/share.rs:5`](../../../../../src/messages/share.rs#L5)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/messages/share.rs:8`](../../../../../src/messages/share.rs#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__share["module share"]:::this
  crate__ikarita__messages__share -.-> crate__ikarita_model
  crate__ikarita__messages__share -.-> crate__ikarita_share
  crate__ikarita__messages__share -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
