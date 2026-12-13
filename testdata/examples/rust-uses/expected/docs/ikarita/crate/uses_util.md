---
type: Part
title: "crate uses_util"
description: "Small helpers, in a package whose name has `_`."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `uses_util`

# crate `uses_util`

- Kind: crate
- Output: library
- Code: [`crates/uses_util/src/lib.rs`](../../../crates/uses_util/src/lib.rs)

## What it does

> Small helpers, in a package whose name has `_`.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `uses-app`](uses-app.md) · exact · Cargo dependency, and 3 relations of parts inside · [`crates/uses-app/Cargo.toml:8`](../../../crates/uses-app/Cargo.toml#L8)

## Neighbours

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary")
  crate__uses_Uutil("crate uses_util · library"):::this
  crate__uses_app --> crate__uses_Uutil
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary"):::outside
  subgraph crate__uses_Uutil ["crate uses_util · library"]
    crate__uses_Uutil__text["module text"]
  end
  crate__uses_app -.-> crate__uses_Uutil__text
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `uses_util::text`](uses_util/text.md) · Text helpers. · uses 0, used by 1
