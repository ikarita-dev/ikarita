---
type: Part
title: "module ikarita::snapshot::pictures"
description: "Writes the pictures of a level into the page with each value one time, so a large repository still fits."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::snapshot`](../snapshot.md) › module `ikarita::snapshot::pictures`

# module `ikarita::snapshot::pictures`

- Kind: module
- Code: [`src/snapshot/pictures.rs`](../../../../../src/snapshot/pictures.rs)

## What it does

The description file:

> Writes the pictures of a level into the page with each value one time, so a large repository still fits.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit 0b9ac8f. The code changed after this text.

The doc comment:

> The pictures of one level in a snapshot (14a, "The levels"): the one of now, the one of the view Change and the ones with each helper. Each value is there one time.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/snapshot/pictures.rs:7`](../../../../../src/snapshot/pictures.rs#L7)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/snapshot/pictures.rs:8`](../../../../../src/snapshot/pictures.rs#L8)
- [module `ikarita::places_json`](../places_json.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/snapshot/pictures.rs:12`](../../../../../src/snapshot/pictures.rs#L12)
- [module `ikarita::snapshot::route`](route.md) · approximate · `use` line · [`src/snapshot/pictures.rs:10`](../../../../../src/snapshot/pictures.rs#L10)

## Used by

- [module `ikarita::snapshot::levels`](levels.md) · approximate · `use` line, path in the code · [`src/snapshot/levels.rs:11`](../../../../../src/snapshot/levels.rs#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__places_Ujson["module places_json"]:::outside
  crate__ikarita__snapshot__levels["module levels"]
  crate__ikarita__snapshot__pictures["module pictures"]:::this
  crate__ikarita__snapshot__route["module route"]
  crate__ikarita__snapshot__levels -.-> crate__ikarita__snapshot__pictures
  crate__ikarita__snapshot__pictures -.-> crate__ikarita_core
  crate__ikarita__snapshot__pictures -.-> crate__ikarita_model
  crate__ikarita__snapshot__pictures -.-> crate__ikarita__places_Ujson
  crate__ikarita__snapshot__pictures -.-> crate__ikarita__snapshot__route
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
