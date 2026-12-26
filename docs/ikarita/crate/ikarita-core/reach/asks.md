---
type: Part
title: "module ikarita-core::reach::asks"
description: "The code with its own way that an address asks (35c): another address, a server action, or a function that a library runs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::reach`](../reach.md) › module `ikarita-core::reach::asks`

# module `ikarita-core::reach::asks`

- Kind: module
- Code: [`crates/core/src/reach/asks.rs`](../../../../../crates/core/src/reach/asks.rs)

## What it does

> The code with its own way that an address asks (35c): another address, a server action, or a function that a library runs. Each one has a number, as an address has.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/reach/asks.rs:5`](../../../../../crates/core/src/reach/asks.rs#L5)
- [module `ikarita-core::run`](../run.md) · approximate · `use` line · [`crates/core/src/reach/asks.rs:7`](../../../../../crates/core/src/reach/asks.rs#L7)

## Used by

- [module `ikarita-core::reach::ways`](ways.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/reach/ways.rs:12`](../../../../../crates/core/src/reach/ways.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__reach__asks["module asks"]:::this
  crate__ikarita_core__reach__ways["module ways"]
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__reach__asks -.-> crate__ikarita_model
  crate__ikarita_core__reach__asks -.-> crate__ikarita_core__run
  crate__ikarita_core__reach__ways -.-> crate__ikarita_core__reach__asks
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
