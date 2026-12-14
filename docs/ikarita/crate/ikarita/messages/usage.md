---
type: Part
title: "module ikarita::messages::usage"
description: "The usage errors of the arguments (10a, \"Options and usage errors\"; 10d, \"The common errors\"): code `usage`, exit 2."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::usage`

# module `ikarita::messages::usage`

- Kind: module
- Code: [`src/messages/usage.rs`](../../../../../src/messages/usage.rs)

## What it does

> The usage errors of the arguments (10a, "Options and usage errors";
> 10d, "The common errors"): code `usage`, exit 2.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/usage.rs:4`](../../../../../src/messages/usage.rs#L4)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, path in the code · [`src/messages/usage.rs:6`](../../../../../src/messages/usage.rs#L6)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__usage["module usage"]:::this
  crate__ikarita__messages__usage -.-> crate__ikarita_model
  crate__ikarita__messages__usage -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
