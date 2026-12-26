---
type: Part
title: "module xtask::ci::oldest"
description: "The build with the oldest Rust (16a): the job `msrv` builds the published program with the `rust-version` of the workspace."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `xtask`](../../xtask.md) › [module `xtask::ci`](../ci.md) › module `xtask::ci::oldest`

# module `xtask::ci::oldest`

- Kind: module
- Code: [`xtask/src/ci/oldest.rs`](../../../../../xtask/src/ci/oldest.rs)

## What it does

> The build with the oldest Rust (16a): the job `msrv` builds the published
> program with the `rust-version` of the workspace. The code that a newer
> Rust accepts can fail there.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`xtask/src/ci/oldest.rs:8`](../../../../../xtask/src/ci/oldest.rs#L8)
- [module `xtask::error`](../error.md) · approximate · `use` line, path in the code · [`xtask/src/ci/oldest.rs:10`](../../../../../xtask/src/ci/oldest.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__xtask__ci__oldest["module oldest"]:::this
  crate__xtask__error["module error"]:::outside
  crate__xtask__ci__oldest -.-> crate__ikarita_model
  crate__xtask__ci__oldest -.-> crate__xtask__error
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
