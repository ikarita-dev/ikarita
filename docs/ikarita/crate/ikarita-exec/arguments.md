---
type: Part
title: "module ikarita-exec::arguments"
description: "The arguments that the runner permits (03e), and the name of a call."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::arguments`

# module `ikarita-exec::arguments`

- Kind: module
- Code: [`crates/exec/src/arguments.rs`](../../../../crates/exec/src/arguments.rs)

## What it does

> The arguments that the runner permits (03e), and the name of a call.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/exec/src/arguments.rs:3`](../../../../crates/exec/src/arguments.rs#L3)

## Used by

- [module `ikarita-exec::language`](language.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:12`](../../../../crates/exec/src/language.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_exec__arguments["module arguments"]:::this
  crate__ikarita_exec__language["module language"]
  crate__ikarita_exec__arguments -.-> crate__ikarita_model
  crate__ikarita_exec__language -.-> crate__ikarita_exec__arguments
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
