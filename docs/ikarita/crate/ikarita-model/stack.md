---
type: Part
title: "module ikarita-model::stack"
description: "The thread with a large stack on which a reader parses and walks its files (04b, 05a)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::stack`

# module `ikarita-model::stack`

- Kind: module
- Code: [`crates/model/src/stack.rs`](../../../../crates/model/src/stack.rs)

## What it does

> The thread with a large stack on which a reader parses and walks its
> files (04b, 05a). The stack is virtual memory: only the pages that the
> work uses are taken.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::runner`](runner.md) · approximate · `use` line, path in the code · [`crates/model/src/stack.rs:5`](../../../../crates/model/src/stack.rs#L5)

Indirect: 5 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__runner["module runner"]
  crate__ikarita_model__stack["module stack"]:::this
  crate__ikarita_model__stack -.-> crate__ikarita_model__runner
  classDef this stroke-width:3px
```
