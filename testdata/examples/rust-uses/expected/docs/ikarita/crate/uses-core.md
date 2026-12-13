---
type: Part
title: "crate uses-core"
description: "The rules of the example: money and orders."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `uses-core`

# crate `uses-core`

- Kind: crate
- Output: library
- Code: [`crates/uses-core/src/lib.rs`](../../../crates/uses-core/src/lib.rs)

## What it does

> The rules of the example: money and orders.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `uses-app`](uses-app.md) · exact · Cargo dependency, and 6 relations of parts inside · [`crates/uses-app/Cargo.toml:7`](../../../crates/uses-app/Cargo.toml#L7)
- [crate `uses-old`](uses-old.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/uses-old/Cargo.toml:7`](../../../crates/uses-old/Cargo.toml#L7)

## Neighbours

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary")
  crate__uses_core("crate uses-core · library"):::this
  crate__uses_old("crate uses-old · library")
  crate__uses_app --> crate__uses_core
  crate__uses_old --> crate__uses_core
  classDef this stroke-width:3px
```

## Inside

This level has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary"):::outside
  crate__uses_old("crate uses-old · library"):::outside
  subgraph crate__uses_core ["crate uses-core · library"]
    crate__uses_core__money["module money"]
    crate__uses_core__order["module order"]
  end
  crate__uses_app -.-> crate__uses_core__money
  crate__uses_app -.-> crate__uses_core__order
  crate__uses_old -.-> crate__uses_core__order
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `uses-core::money`](uses-core/money.md) · An amount of money. · uses 0, used by 1
- [module `uses-core::order`](uses-core/order.md) · An order and its state. · uses 0, used by 2
