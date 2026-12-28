---
type: Part
title: "module ikarita::snapshot::route"
description: "Makes the text of the route of a line short, with steps that start at the point before; the browser draws the same line."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::snapshot`](../snapshot.md) › module `ikarita::snapshot::route`

# module `ikarita::snapshot::route`

- Kind: module
- Code: [`src/snapshot/route.rs`](../../../../../src/snapshot/route.rs)

## What it does

The description file:

> Makes the text of the route of a line short, with steps that start at the point before; the browser draws the same line.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit 0b9ac8f.

The doc comment:

> The route of a line in a snapshot (14a, "The levels"): the path of 08b with relative steps, which the browser draws the same. Its numbers are small, so the page of a large repository is much smaller.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::snapshot::pictures`](pictures.md) · approximate · `use` line · [`src/snapshot/pictures.rs:10`](../../../../../src/snapshot/pictures.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__snapshot__pictures["module pictures"]
  crate__ikarita__snapshot__route["module route"]:::this
  crate__ikarita__snapshot__pictures -.-> crate__ikarita__snapshot__route
  classDef this stroke-width:3px
```
