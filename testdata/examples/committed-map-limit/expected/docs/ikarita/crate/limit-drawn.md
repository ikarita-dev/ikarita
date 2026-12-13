---
type: Part
title: "crate limit-drawn"
description: "A level with exactly 10 boxes, 20 lines and 5 boxes in one rank."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `limit-drawn`

# crate `limit-drawn`

- Kind: crate
- Output: library
- Code: [`crates/limit-drawn/src/lib.rs`](../../../crates/limit-drawn/src/lib.rs)

## What it does

> A level with exactly 10 boxes, 20 lines and 5 boxes in one rank.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 10 parts inside, 0 related parts outside and 20 relations.

```mermaid
flowchart TB
  subgraph crate__limit_drawn ["crate limit-drawn · library"]
    crate__limit_drawn__b1["module b1"]
    crate__limit_drawn__b2["module b2"]
    crate__limit_drawn__b3["module b3"]
    crate__limit_drawn__b4["module b4"]
    crate__limit_drawn__b5["module b5"]
    crate__limit_drawn__t1["module t1"]
    crate__limit_drawn__t2["module t2"]
    crate__limit_drawn__t3["module t3"]
    crate__limit_drawn__t4["module t4"]
    crate__limit_drawn__t5["module t5"]
  end
  crate__limit_drawn__t1 -.-> crate__limit_drawn__b1
  crate__limit_drawn__t1 -.-> crate__limit_drawn__b3
  crate__limit_drawn__t1 -.-> crate__limit_drawn__b4
  crate__limit_drawn__t1 -.-> crate__limit_drawn__b5
  crate__limit_drawn__t2 -.-> crate__limit_drawn__b1
  crate__limit_drawn__t2 -.-> crate__limit_drawn__b2
  crate__limit_drawn__t2 -.-> crate__limit_drawn__b4
  crate__limit_drawn__t2 -.-> crate__limit_drawn__b5
  crate__limit_drawn__t3 -.-> crate__limit_drawn__b1
  crate__limit_drawn__t3 -.-> crate__limit_drawn__b2
  crate__limit_drawn__t3 -.-> crate__limit_drawn__b3
  crate__limit_drawn__t3 -.-> crate__limit_drawn__b5
  crate__limit_drawn__t4 -.-> crate__limit_drawn__b1
  crate__limit_drawn__t4 -.-> crate__limit_drawn__b2
  crate__limit_drawn__t4 -.-> crate__limit_drawn__b3
  crate__limit_drawn__t4 -.-> crate__limit_drawn__b4
  crate__limit_drawn__t5 -.-> crate__limit_drawn__b1
  crate__limit_drawn__t5 -.-> crate__limit_drawn__b3
  crate__limit_drawn__t5 -.-> crate__limit_drawn__b4
  crate__limit_drawn__t5 -.-> crate__limit_drawn__b5
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `limit-drawn::t1`](limit-drawn/t1.md) · The part t1. · uses 4, used by 0
- [module `limit-drawn::t2`](limit-drawn/t2.md) · The part t2. · uses 4, used by 0
- [module `limit-drawn::t3`](limit-drawn/t3.md) · The part t3. · uses 4, used by 0
- [module `limit-drawn::t4`](limit-drawn/t4.md) · The part t4. · uses 4, used by 0
- [module `limit-drawn::t5`](limit-drawn/t5.md) · The part t5. · uses 4, used by 0

### Row 2

- [module `limit-drawn::b1`](limit-drawn/b1.md) · The part b1. · uses 0, used by 5
- [module `limit-drawn::b2`](limit-drawn/b2.md) · The part b2. · uses 0, used by 3
- [module `limit-drawn::b3`](limit-drawn/b3.md) · The part b3. · uses 0, used by 4
- [module `limit-drawn::b4`](limit-drawn/b4.md) · The part b4. · uses 0, used by 4
- [module `limit-drawn::b5`](limit-drawn/b5.md) · The part b5. · uses 0, used by 4
