---
type: Part
title: "module garden::beds"
description: "The beds and what grows in them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `garden`](../garden.md) › module `garden::beds`

# module `garden::beds`

- Kind: module
- Code: [`crates/garden/src/beds.rs`](../../../../crates/garden/src/beds.rs)

## What it does

> The beds and what grows in them.

## Entry points and pages

None.

## Uses

- [module `garden::seeds`](seeds.md) · approximate · `use` line · [`crates/garden/src/beds.rs:3`](../../../../crates/garden/src/beds.rs#L3)
- [module `garden::water`](water.md) · approximate · `use` line · [`crates/garden/src/beds.rs:4`](../../../../crates/garden/src/beds.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__garden__beds["module beds"]:::this
  crate__garden__seeds["module seeds"]
  crate__garden__water["module water"]
  crate__garden__beds -.-> crate__garden__seeds
  crate__garden__beds -.-> crate__garden__water
  classDef this stroke-width:3px
```
