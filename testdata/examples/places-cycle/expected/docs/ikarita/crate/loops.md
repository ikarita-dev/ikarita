---
type: Part
title: "crate loops"
description: "Turns a list of steps into a round trip."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `loops`

# crate `loops`

- Kind: crate
- Output: library
- Code: [`crates/loops/src/lib.rs`](../../../crates/loops/src/lib.rs)

## What it does

> Turns a list of steps into a round trip.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 2 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph crate__loops ["crate loops · library"]
    crate__loops__alpha["module alpha"]
    crate__loops__beta["module beta"]
  end
  crate__loops__alpha -.-> crate__loops__beta
  crate__loops__beta -.-> crate__loops__alpha
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `loops::alpha`](loops/alpha.md) · The first half of the round trip. · uses 1, used by 1

### Row 2

- [module `loops::beta`](loops/beta.md) · The second half of the round trip. · uses 1, used by 1
