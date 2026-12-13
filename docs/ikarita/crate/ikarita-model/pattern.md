---
type: Part
title: "module ikarita-model::pattern"
description: "The part of the boundary of a pattern (03c) that does not depend on the syntax tree of a reader: what a pattern gives, one item that it finds, and the budget that keeps its work linear on hostile input."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::pattern`

# module `ikarita-model::pattern`

- Kind: module
- Code: [`crates/model/src/pattern.rs`](../../../../crates/model/src/pattern.rs)

## What it does

> The part of the boundary of a pattern (03c) that does not depend on
> the syntax tree of a reader: what a pattern gives, one item that it
> finds, and the budget that keeps its work linear on hostile input.
> The unit and the trait of a pattern are in each reader, because each
> reader has its own syntax tree.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/pattern.rs:7`](../../../../crates/model/src/pattern.rs#L7)
- [module `ikarita-model::values`](values.md) · approximate · `use` line · [`crates/model/src/pattern.rs:8`](../../../../crates/model/src/pattern.rs#L8)

Indirect: 2 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__pattern["module pattern"]:::this
  crate__ikarita_model__values["module values"]
  crate__ikarita_model__pattern -.-> crate__ikarita_model__map
  crate__ikarita_model__pattern -.-> crate__ikarita_model__values
  classDef this stroke-width:3px
```
