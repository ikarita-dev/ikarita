---
type: Part
title: "module ikarita::messages::history"
description: "The messages of the change view (10d; 13a): `since-not-commit`, `look-not-recorded` and `compared-map-failed`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::history`

# module `ikarita::messages::history`

- Kind: module
- Code: [`src/messages/history.rs`](../../../../../src/messages/history.rs)

## What it does

> The messages of the change view (10d; 13a): `since-not-commit`,
> `look-not-recorded` and `compared-map-failed`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/history.rs:6`](../../../../../src/messages/history.rs#L6)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/messages/history.rs:5`](../../../../../src/messages/history.rs#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__history["module history"]:::this
  crate__ikarita__messages__history -.-> crate__ikarita_model
  crate__ikarita__messages__history -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
