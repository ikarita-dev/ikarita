---
type: Part
title: "module ikarita::messages::programs"
description: "The words for a program of the computer that the tool needs and does not find (10d): `git` and `go`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::programs`

# module `ikarita::messages::programs`

- Kind: module
- Code: [`src/messages/programs.rs`](../../../../../src/messages/programs.rs)

## What it does

> The words for a program of the computer that the tool needs and does not
> find (10d): `git` and `go`. No program of the repository runs (D1082), so
> a person who sees it in the `PATH` learns why the tool does not.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/programs.rs:5`](../../../../../src/messages/programs.rs#L5)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, path in the code · [`src/messages/programs.rs:8`](../../../../../src/messages/programs.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__programs["module programs"]:::this
  crate__ikarita__messages__programs -.-> crate__ikarita_model
  crate__ikarita__messages__programs -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
