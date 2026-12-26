---
type: Part
title: "module ikarita-core::unread"
description: "Names the manifests that ikarita cannot read or that are empty, so that no description goes with a part that is only hidden."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::unread`

# module `ikarita-core::unread`

- Kind: module
- Code: [`crates/core/src/unread.rs`](../../../../crates/core/src/unread.rs)

## What it does

The description file:

> Names the manifests that ikarita cannot read or that are empty, so that no description goes with a part that is only hidden.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 05ae807. The code changed after this text.

The doc comment:

> The files that say which parts there are and that nobody can read now
> (29a, D985): the ones of the readers, and each manifest with nothing in
> it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/unread.rs:8`](../../../../crates/core/src/unread.rs#L8)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/unread.rs:10`](../../../../crates/core/src/unread.rs#L10)

Indirect: 29 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · path in the code · [`crates/core/src/build.rs:158`](../../../../crates/core/src/build.rs#L158)

Indirect: 26 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__unread["module unread"]:::this
  crate__ikarita_core__build -.-> crate__ikarita_core__unread
  crate__ikarita_core__unread -.-> crate__ikarita_model
  crate__ikarita_core__unread -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
