---
type: Part
title: "module ikarita::snapshot::levels"
description: "Puts the pictures of the map with their places into the data of the page, with the second picture that only the view Change draws."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::snapshot`](../snapshot.md) › module `ikarita::snapshot::levels`

# module `ikarita::snapshot::levels`

- Kind: module
- Code: [`src/snapshot/levels.rs`](../../../../../src/snapshot/levels.rs)

## What it does

The description file:

> Puts the pictures of the map with their places into the data of the page, with the second picture that only the view Change draws.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 2ea6a64. The code changed after this text.

The doc comment:

> The levels of a snapshot with their places (14a), and the picture that only the view Change draws (33a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/snapshot/levels.rs:7`](../../../../../src/snapshot/levels.rs#L7)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/snapshot/levels.rs:8`](../../../../../src/snapshot/levels.rs#L8)
- [module `ikarita::levels_json`](../levels_json.md) · approximate · `use` line, path in the code · [`src/snapshot/levels.rs:11`](../../../../../src/snapshot/levels.rs#L11)
- [module `ikarita::places_json`](../places_json.md) · approximate · `use` line, path in the code · [`src/snapshot/levels.rs:12`](../../../../../src/snapshot/levels.rs#L12)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__levels_Ujson["module levels_json"]:::outside
  crate__ikarita__places_Ujson["module places_json"]:::outside
  crate__ikarita__snapshot__levels["module levels"]:::this
  crate__ikarita__snapshot__levels -.-> crate__ikarita_core
  crate__ikarita__snapshot__levels -.-> crate__ikarita_model
  crate__ikarita__snapshot__levels -.-> crate__ikarita__levels_Ujson
  crate__ikarita__snapshot__levels -.-> crate__ikarita__places_Ujson
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
