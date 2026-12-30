---
type: Part
title: "module ikarita-core::flow::pairs"
description: "Decides if the helpers of a picture stand in one or two columns, and gives the place of each one."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::pairs`

# module `ikarita-core::flow::pairs`

- Kind: module
- Code: [`crates/core/src/flow/pairs.rs`](../../../../../crates/core/src/flow/pairs.rs)

## What it does

The description file:

> Decides if the helpers of a picture stand in one or two columns, and gives the place of each one. Two columns are used only when the complete picture is then at least one tenth larger on the screen.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit a5f9ce5. The code changed after this text.

The doc comment:

> The two columns of the helpers (33c): the most used one is at the left,
> the next one at its right.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::flow::layout`](layout.md) · approximate · `use` line · [`crates/core/src/flow/pairs.rs:4`](../../../../../crates/core/src/flow/pairs.rs#L4)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/flow/pairs.rs:6`](../../../../../crates/core/src/flow/pairs.rs#L6)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/flow/pairs.rs:7`](../../../../../crates/core/src/flow/pairs.rs#L7)

Indirect: 8 more parts, through the parts above.

## Used by

- [module `ikarita-core::flow::layout`](layout.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/layout.rs:5`](../../../../../crates/core/src/flow/layout.rs#L5)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__flow__layout["module layout"]
  crate__ikarita_core__flow__pairs["module pairs"]:::this
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__flow__layout -.-> crate__ikarita_core__flow__pairs
  crate__ikarita_core__flow__pairs -.-> crate__ikarita_core__flow__layout
  crate__ikarita_core__flow__pairs -.-> crate__ikarita_core__levels
  crate__ikarita_core__flow__pairs -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
