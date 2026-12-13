---
type: Part
title: "module fleet-dispatch::jobs"
description: "The jobs of the dispatch of the drivers that run later."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-dispatch`](../fleet-dispatch.md) › module `fleet-dispatch::jobs`

# module `fleet-dispatch::jobs`

- Kind: module
- Code: [`crates/fleet-dispatch/src/jobs.rs`](../../../../crates/fleet-dispatch/src/jobs.rs)

## What it does

> The jobs of the dispatch of the drivers that run later.

## Entry points and pages

None.

## Uses

- [module `fleet-dispatch::handlers`](handlers.md) · approximate · `use` line · [`crates/fleet-dispatch/src/jobs.rs:3`](../../../../crates/fleet-dispatch/src/jobs.rs#L3)

Indirect: 5 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__fleet_dispatch__handlers["module handlers"]
  crate__fleet_dispatch__jobs["module jobs"]:::this
  crate__fleet_dispatch__jobs -.-> crate__fleet_dispatch__handlers
  classDef this stroke-width:3px
```
