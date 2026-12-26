---
type: Part
title: "module ikarita::comment::json"
description: "The JSON of `comment --json` (37a): the same facts as the text, for a program that makes its own text."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::comment`](../comment.md) › module `ikarita::comment::json`

# module `ikarita::comment::json`

- Kind: module
- Code: [`src/comment/json.rs`](../../../../../src/comment/json.rs)

## What it does

> The JSON of `comment --json` (37a): the same facts as the text, for a program that makes its own text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line, path in the code · [`src/comment/json.rs:3`](../../../../../src/comment/json.rs#L3)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`src/comment/json.rs:4`](../../../../../src/comment/json.rs#L4)
- [module `ikarita::unread_json`](../unread_json.md) · approximate · `use` line · [`src/comment/json.rs:8`](../../../../../src/comment/json.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__comment__json["module json"]:::this
  crate__ikarita__unread_Ujson["module unread_json"]:::outside
  crate__ikarita__comment__json -.-> crate__ikarita_core
  crate__ikarita__comment__json -.-> crate__ikarita_model
  crate__ikarita__comment__json -.-> crate__ikarita__unread_Ujson
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
