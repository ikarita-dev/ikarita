---
type: Part
title: "module ikarita-core::frameworks"
description: "Says which frameworks the map follows from a request to the tables, and what stays out for each one."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::frameworks`

# module `ikarita-core::frameworks`

- Kind: module
- Code: [`crates/core/src/frameworks.rs`](../../../../crates/core/src/frameworks.rs)

## What it does

The description file:

> Says which frameworks the map follows from a request to the tables, and what stays out for each one. The first page of a map takes its lines about requests and tables from it.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit 647f698.

The doc comment:

> The frameworks whose apps the map follows from a request to the tables
> (39b): their names, and what the map does not find in an app of each one.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/frameworks.rs:6`](../../../../crates/core/src/frameworks.rs#L6)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/frameworks.rs:8`](../../../../crates/core/src/frameworks.rs#L8)

Indirect: 30 more parts, through the parts above.

## Used by

- [module `ikarita-core::not_looked_for`](not_looked_for.md) · approximate · `use` line, path in the code · [`crates/core/src/not_looked_for.rs:6`](../../../../crates/core/src/not_looked_for.rs#L6)

Indirect: 28 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__frameworks["module frameworks"]:::this
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__frameworks -.-> crate__ikarita_model
  crate__ikarita_core__frameworks -.-> crate__ikarita_core__run
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__frameworks
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
