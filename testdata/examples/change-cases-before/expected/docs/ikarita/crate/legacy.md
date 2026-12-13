---
type: Part
title: "crate legacy"
description: "The old export of the rows."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `legacy`

# crate `legacy`

- Kind: crate
- Output: library
- Code: [`crates/legacy/src/lib.rs`](../../../crates/legacy/src/lib.rs)

## What it does

> The old export of the rows.

## Entry points and pages

None.

## Uses

- [crate `data`](data.md) · exact · Cargo dependency · [`crates/legacy/Cargo.toml:8`](../../../crates/legacy/Cargo.toml#L8)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__data("crate data · library")
  crate__legacy("crate legacy · library"):::this
  crate__legacy --> crate__data
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__legacy ["crate legacy · library"]
    crate__legacy__export["module export"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `legacy::export`](legacy/export.md) · Writes the rows to a file. · uses 0, used by 0
