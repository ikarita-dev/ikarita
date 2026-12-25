---
type: Part
title: "module ikarita-core::request::words"
description: "The place of the word of each line (33b, \"The lines\"): beside its line, on no box, no other line and no other word."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::words`

# module `ikarita-core::request::words`

- Kind: module
- Code: [`crates/core/src/request/words.rs`](../../../../../crates/core/src/request/words.rs)

## What it does

> The place of the word of each line (33b, "The lines"): beside its line,
> on no box, no other line and no other word.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::request::shapes`](shapes.md) · approximate · `use` line · [`crates/core/src/request/words.rs:4`](../../../../../crates/core/src/request/words.rs#L4)

## Used by

- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line, path in the code · [`crates/core/src/request/drawing.rs:12`](../../../../../crates/core/src/request/drawing.rs#L12)

Indirect: 12 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__request__drawing["module drawing"]
  crate__ikarita_core__request__shapes["module shapes"]
  crate__ikarita_core__request__words["module words"]:::this
  crate__ikarita_core__request__drawing -.-> crate__ikarita_core__request__words
  crate__ikarita_core__request__words -.-> crate__ikarita_core__request__shapes
  classDef this stroke-width:3px
```
