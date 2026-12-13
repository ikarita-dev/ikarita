---
type: Part
title: "crate garden"
description: "Plans the beds of a small garden."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `garden`

# crate `garden`

- Kind: crate
- Output: library
- Code: [`crates/garden/src/lib.rs`](../../../crates/garden/src/lib.rs)

## What it does

> Plans the beds of a small garden.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 3 parts inside, 0 related parts outside and 3 relations.

```mermaid
flowchart TB
  subgraph crate__garden ["crate garden · library"]
    crate__garden__beds["module beds"]
    crate__garden__seeds["module seeds"]
    crate__garden__water["module water"]
  end
  crate__garden__beds -.-> crate__garden__seeds
  crate__garden__beds -.-> crate__garden__water
  crate__garden__water -.-> crate__garden__seeds
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `garden::beds`](garden/beds.md) · The beds and what grows in them. · uses 2, used by 0

### Row 2

- [module `garden::seeds`](garden/seeds.md) · The seeds that the garden keeps. · uses 0, used by 2
- [module `garden::water`](garden/water.md) · When each bed gets water. · uses 1, used by 1
