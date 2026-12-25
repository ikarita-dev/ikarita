---
type: Part
title: "module ikarita-core::levels::home"
description: "Chooses the part that the page opens first: the only app, or the only app that answers requests."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::levels`](../levels.md) › module `ikarita-core::levels::home`

# module `ikarita-core::levels::home`

- Kind: module
- Code: [`crates/core/src/levels/home.rs`](../../../../../crates/core/src/levels/home.rs)

## What it does

The description file:

> Chooses the part that the page opens first: the only app, or the only app that answers requests. A library or an engine that an app mounts does not count.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit a5d986e. The code changed after this text.

The doc comment:

> The part that home has open (07b).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/levels/home.rs:5`](../../../../../crates/core/src/levels/home.rs#L5)
- [module `ikarita-core::build`](../build.md) · approximate · `use` line · [`crates/core/src/levels/home.rs:7`](../../../../../crates/core/src/levels/home.rs#L7)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line, path in the code · [`crates/core/src/levels/home.rs:8`](../../../../../crates/core/src/levels/home.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]:::outside
  crate__ikarita_core__levels__home["module home"]:::this
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__levels__home -.-> crate__ikarita_model
  crate__ikarita_core__levels__home -.-> crate__ikarita_core__build
  crate__ikarita_core__levels__home -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
