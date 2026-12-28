---
type: Part
title: "module ikarita-core::request::drawing::room"
description: "Knows the size of a picture and the places in it that no line and no word can use."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::drawing`](../drawing.md) › module `ikarita-core::request::drawing::room`

# module `ikarita-core::request::drawing::room`

- Kind: module
- Code: [`crates/core/src/request/drawing/room.rs`](../../../../../../crates/core/src/request/drawing/room.rs)

## What it does

The description file:

> Knows the size of a picture and the places in it that no line and no word can use.

Written by claude-code/claude-opus-5-6 on 2026-12-27, for commit b861aef. The code changed after this text.

The doc comment:

> The room that a drawing takes: its frames, the places that no line and no
> word can use, and its size.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::request::inside`](../inside.md) · approximate · `use` line · [`crates/core/src/request/drawing/room.rs:5`](../../../../../../crates/core/src/request/drawing/room.rs#L5)
- [module `ikarita-core::request::outside`](../outside.md) · approximate · `use` line · [`crates/core/src/request/drawing/room.rs:6`](../../../../../../crates/core/src/request/drawing/room.rs#L6)
- [module `ikarita-core::request::shapes`](../shapes.md) · approximate · `use` line · [`crates/core/src/request/drawing/room.rs:7`](../../../../../../crates/core/src/request/drawing/room.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__request__drawing__room["module room"]:::this
  crate__ikarita_core__request__inside["module inside"]:::outside
  crate__ikarita_core__request__outside["module outside"]:::outside
  crate__ikarita_core__request__shapes["module shapes"]:::outside
  crate__ikarita_core__request__drawing__room -.-> crate__ikarita_core__request__inside
  crate__ikarita_core__request__drawing__room -.-> crate__ikarita_core__request__outside
  crate__ikarita_core__request__drawing__room -.-> crate__ikarita_core__request__shapes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
