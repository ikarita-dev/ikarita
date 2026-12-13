---
type: Part
title: "crate uses-old"
description: "An old crate of the edition 2015."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `uses-old`

# crate `uses-old`

- Kind: crate
- Output: library
- Code: [`crates/uses-old/src/lib.rs`](../../../crates/uses-old/src/lib.rs)

## What it does

> An old crate of the edition 2015.

## Entry points and pages

None.

## Uses

- [crate `uses-core`](uses-core.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/uses-old/Cargo.toml:7`](../../../crates/uses-old/Cargo.toml#L7)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__uses_core("crate uses-core · library")
  crate__uses_old("crate uses-old · library"):::this
  crate__uses_old --> crate__uses_core
  classDef this stroke-width:3px
```

## Inside

This level has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  crate__uses_core("crate uses-core · library"):::outside
  subgraph crate__uses_old ["crate uses-old · library"]
    crate__uses_old__report["module report"]
    crate__uses_old__summary["module summary"]
  end
  crate__uses_old__report -.-> crate__uses_core
  crate__uses_old__report -.-> crate__uses_old__summary
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `uses-old::report`](uses-old/report.md) · The report. · uses 2, used by 0

### Row 2

- [module `uses-old::summary`](uses-old/summary.md) · The summary lines. · uses 0, used by 1
