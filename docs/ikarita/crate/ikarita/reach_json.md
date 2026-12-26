---
type: Part
title: "module ikarita::reach_json"
description: "Writes, in the data of the page, the routes that reach each file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::reach_json`

# module `ikarita::reach_json`

- Kind: module
- Code: [`src/reach_json.rs`](../../../../src/reach_json.rs)

## What it does

The description file:

> Writes, in the data of the page, the routes that reach each file. The page reads it for the list Addresses to check. Each file has the exact routes first, then the approximate ones, as runs of numbers.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 4a21546. The code changed after this text.

The doc comment:

> The routes that reach each file (33b) and the way of each address (35a), in a snapshot (14a, "The top level"): the JSON form of the core data.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, path in the code · [`src/reach_json.rs:5`](../../../../src/reach_json.rs#L5)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`src/reach_json.rs:6`](../../../../src/reach_json.rs#L6)

## Used by

- [module `ikarita::snapshot`](snapshot.md) · approximate · `use` line · [`src/snapshot.rs:23`](../../../../src/snapshot.rs#L23)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__reach_Ujson["module reach_json"]:::this
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__reach_Ujson -.-> crate__ikarita_core
  crate__ikarita__reach_Ujson -.-> crate__ikarita_model
  crate__ikarita__snapshot -.-> crate__ikarita__reach_Ujson
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
