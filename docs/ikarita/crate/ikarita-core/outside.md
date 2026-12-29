---
type: Part
title: "module ikarita-core::outside"
description: "Says which code of the repository is in no part of the map because of its place: a git submodule, and Go and Rust files with no manifest above them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::outside`

# module `ikarita-core::outside`

- Kind: module
- Code: [`crates/core/src/outside.rs`](../../../../crates/core/src/outside.rs)

## What it does

The description file:

> Says which code of the repository is in no part of the map because of its place: a git submodule, and Go and Rust files with no manifest above them.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit 8fab62d.

The doc comment:

> The code of the repository that is in no part of the map, because of its
> place (39d): a submodule, and the files of Go and of Rust with no manifest
> in a folder above. These readers start from the manifests, so they never
> see such a file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/outside.rs:8`](../../../../crates/core/src/outside.rs#L8)
- [module `ikarita-core::not_read`](not_read.md) · approximate · `use` line · [`crates/core/src/outside.rs:10`](../../../../crates/core/src/outside.rs#L10)

## Used by

- [module `ikarita-core::build`](build.md) · approximate · path in the code · [`crates/core/src/build.rs:136`](../../../../crates/core/src/build.rs#L136)
- [module `ikarita-core::not_looked_for`](not_looked_for.md) · approximate · path in the code · [`crates/core/src/not_looked_for.rs:117`](../../../../crates/core/src/not_looked_for.rs#L117)

Indirect: 28 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]
  crate__ikarita_core__not_Uread["module not_read"]
  crate__ikarita_core__outside["module outside"]:::this
  crate__ikarita_core__build -.-> crate__ikarita_core__outside
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__outside
  crate__ikarita_core__outside -.-> crate__ikarita_model
  crate__ikarita_core__outside -.-> crate__ikarita_core__not_Uread
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
