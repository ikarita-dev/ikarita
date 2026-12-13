---
type: Part
title: "module garden::seeds"
description: "The seeds that the garden keeps."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `garden`](../garden.md) › module `garden::seeds`

# module `garden::seeds`

- Kind: module
- Code: [`crates/garden/src/seeds.rs`](../../../../crates/garden/src/seeds.rs)

## What it does

> The seeds that the garden keeps.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `garden::beds`](beds.md) · approximate · `use` line · [`crates/garden/src/beds.rs:3`](../../../../crates/garden/src/beds.rs#L3)
- [module `garden::water`](water.md) · approximate · `use` line · [`crates/garden/src/water.rs:3`](../../../../crates/garden/src/water.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__garden__beds["module beds"]
  crate__garden__seeds["module seeds"]:::this
  crate__garden__water["module water"]
  crate__garden__beds -.-> crate__garden__seeds
  crate__garden__water -.-> crate__garden__seeds
  classDef this stroke-width:3px
```
