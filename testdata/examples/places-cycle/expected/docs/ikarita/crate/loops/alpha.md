---
type: Part
title: "module loops::alpha"
description: "The first half of the round trip."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `loops`](../loops.md) › module `loops::alpha`

# module `loops::alpha`

- Kind: module
- Code: [`crates/loops/src/alpha.rs`](../../../../crates/loops/src/alpha.rs)

## What it does

> The first half of the round trip.

## Entry points and pages

None.

## Uses

- [module `loops::beta`](beta.md) · approximate · `use` line · [`crates/loops/src/alpha.rs:3`](../../../../crates/loops/src/alpha.rs#L3)

## Used by

- [module `loops::beta`](beta.md) · approximate · `use` line · [`crates/loops/src/beta.rs:3`](../../../../crates/loops/src/beta.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__loops__alpha["module alpha"]:::this
  crate__loops__beta["module beta"]
  crate__loops__alpha -.-> crate__loops__beta
  crate__loops__beta -.-> crate__loops__alpha
  classDef this stroke-width:3px
```
