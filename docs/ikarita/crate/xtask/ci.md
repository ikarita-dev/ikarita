---
type: Part
title: "module xtask::ci"
description: "The task `ci`: runs on this computer the steps of the jobs `lint` and `test` of `.github/workflows/ci.yml` (16b), in their order, and stops at the first step that fails."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::ci`

# module `xtask::ci`

- Kind: module
- Code: [`xtask/src/ci.rs`](../../../../xtask/src/ci.rs)

## What it does

> The task `ci`: runs on this computer the steps of the jobs `lint` and
> `test` of `.github/workflows/ci.yml` (16b), in their order, and stops at
> the first step that fails.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`xtask/src/ci.rs:13`](../../../../xtask/src/ci.rs#L13)
- [module `xtask::error`](error.md) · approximate · `use` line, path in the code · [`xtask/src/ci.rs:15`](../../../../xtask/src/ci.rs#L15)
- [module `xtask::git`](git.md) · approximate · `use` line, path in the code · [`xtask/src/ci.rs:16`](../../../../xtask/src/ci.rs#L16)
- [module `xtask::lines`](lines.md) · approximate · `use` line · [`xtask/src/ci.rs:17`](../../../../xtask/src/ci.rs#L17)
- [module `xtask::name`](name.md) · approximate · `use` line · [`xtask/src/ci.rs:17`](../../../../xtask/src/ci.rs#L17)

Indirect: 2 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__xtask__ci["module ci"]:::this
  crate__xtask__error["module error"]
  crate__xtask__git["module git"]
  crate__xtask__lines["module lines"]
  crate__xtask__name["module name"]
  crate__xtask__ci -.-> crate__ikarita_model
  crate__xtask__ci -.-> crate__xtask__error
  crate__xtask__ci -.-> crate__xtask__git
  crate__xtask__ci -.-> crate__xtask__lines
  crate__xtask__ci -.-> crate__xtask__name
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
