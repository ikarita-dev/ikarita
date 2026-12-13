---
type: Part
title: "module garden::water"
description: "When each bed gets water."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `garden`](../garden.md) › module `garden::water`

# module `garden::water`

- Kind: module
- Code: [`crates/garden/src/water.rs`](../../../../crates/garden/src/water.rs)

## What it does

> When each bed gets water.

## Entry points and pages

None.

## Uses

- [module `garden::seeds`](seeds.md) · approximate · `use` line · [`crates/garden/src/water.rs:3`](../../../../crates/garden/src/water.rs#L3)

## Used by

- [module `garden::beds`](beds.md) · approximate · `use` line · [`crates/garden/src/beds.rs:4`](../../../../crates/garden/src/beds.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__garden__beds["module beds"]
  crate__garden__seeds["module seeds"]
  crate__garden__water["module water"]:::this
  crate__garden__beds -.-> crate__garden__water
  crate__garden__water -.-> crate__garden__seeds
  classDef this stroke-width:3px
```
