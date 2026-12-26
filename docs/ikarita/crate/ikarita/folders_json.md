---
type: Part
title: "module ikarita::folders_json"
description: "Puts the folders of the map into the page, with the boxes inside each folder and the number of relations between them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::folders_json`

# module `ikarita::folders_json`

- Kind: module
- Code: [`src/folders_json.rs`](../../../../src/folders_json.rs)

## What it does

The description file:

> Puts the folders of the map into the page, with the boxes inside each folder and the number of relations between them.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 4d32be4.

The doc comment:

> The folders of the map of now in the page (20a, "The data").

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/folders_json.rs:3`](../../../../src/folders_json.rs#L3)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`src/folders_json.rs:4`](../../../../src/folders_json.rs#L4)

## Used by

- [module `ikarita::snapshot`](snapshot.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:19`](../../../../src/snapshot.rs#L19)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__folders_Ujson["module folders_json"]:::this
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__folders_Ujson -.-> crate__ikarita_core
  crate__ikarita__folders_Ujson -.-> crate__ikarita_model
  crate__ikarita__snapshot -.-> crate__ikarita__folders_Ujson
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
