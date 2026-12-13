---
type: Part
title: "module uses-core::money"
description: "An amount of money."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `uses-core`](../uses-core.md) › module `uses-core::money`

# module `uses-core::money`

- Kind: module
- Code: [`crates/uses-core/src/money.rs`](../../../../crates/uses-core/src/money.rs)

## What it does

> An amount of money.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `uses-app`](../uses-app.md) · approximate · 2 relations of parts inside · [`crates/uses-app/src/api.rs:6`](../../../../crates/uses-app/src/api.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary"):::outside
  crate__uses_core__money["module money"]:::this
  crate__uses_app -.-> crate__uses_core__money
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary"):::outside
  subgraph crate__uses_core__money ["module money"]
    crate__uses_core__money__rates["module rates"]
  end
  crate__uses_app -.-> crate__uses_core__money__rates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `uses-core::money::rates`](money/rates.md) · The rates of exchange. · uses 0, used by 1
