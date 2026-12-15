---
type: Part
title: "module ikarita::messages::open"
description: "The messages of `open` (10d, \"The messages of open\"): `bad-position`, `no-cache-folder`, `out-is-folder` and `out-in-map-folder`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::open`

# module `ikarita::messages::open`

- Kind: module
- Code: [`src/messages/open.rs`](../../../../../src/messages/open.rs)

## What it does

> The messages of `open` (10d, "The messages of open"): `bad-position`,
> `no-cache-folder`, `out-is-folder` and `out-in-map-folder`. The
> messages of the compared point are in `history`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/messages/open.rs:5`](../../../../../src/messages/open.rs#L5)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/open.rs:6`](../../../../../src/messages/open.rs#L6)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/messages/open.rs:9`](../../../../../src/messages/open.rs#L9)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__open["module open"]:::this
  crate__ikarita__messages__open -.-> crate__ikarita_core
  crate__ikarita__messages__open -.-> crate__ikarita_model
  crate__ikarita__messages__open -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
