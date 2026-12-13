---
type: Part
title: "crate shop-worker"
description: "Takes the jobs of the shop from the queue."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-worker`

# crate `shop-worker`

- Kind: crate
- Output: binary
- Code: [`shop-worker/src/main.rs`](../../../shop-worker/src/main.rs)

## What it does

> Takes the jobs of the shop from the queue.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__shop_worker ["crate shop-worker · binary"]
    crate__shop_worker__queue["module queue"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `shop-worker::queue`](shop-worker/queue.md) · Reads the next job. · uses 0, used by 0
