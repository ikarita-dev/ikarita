---
type: Part
title: "module ikarita-exec::language"
description: "The `CommandRunner` of `cargo` and `go` (03e): the permitted arguments, the search on the PATH, the folder of the tree, the environment, the time limit of 60 seconds, and the removal of the root from the standard error."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::language`

# module `ikarita-exec::language`

- Kind: module
- Code: [`crates/exec/src/language.rs`](../../../../crates/exec/src/language.rs)

## What it does

> The `CommandRunner` of `cargo` and `go` (03e): the permitted
> arguments, the search on the PATH, the folder of the tree, the
> environment, the time limit of 60 seconds, and the removal of the root
> from the standard error.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:12`](../../../../crates/exec/src/language.rs#L12)
- [module `ikarita-exec::arguments`](arguments.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:14`](../../../../crates/exec/src/language.rs#L14)
- [module `ikarita-exec::call`](call.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:15`](../../../../crates/exec/src/language.rs#L15)
- [module `ikarita-exec::channel`](channel.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:16`](../../../../crates/exec/src/language.rs#L16)
- [module `ikarita-exec::strip`](strip.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:17`](../../../../crates/exec/src/language.rs#L17)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_exec__arguments["module arguments"]
  crate__ikarita_exec__call["module call"]
  crate__ikarita_exec__channel["module channel"]
  crate__ikarita_exec__language["module language"]:::this
  crate__ikarita_exec__strip["module strip"]
  crate__ikarita_exec__language -.-> crate__ikarita_model
  crate__ikarita_exec__language -.-> crate__ikarita_exec__arguments
  crate__ikarita_exec__language -.-> crate__ikarita_exec__call
  crate__ikarita_exec__language -.-> crate__ikarita_exec__channel
  crate__ikarita_exec__language -.-> crate__ikarita_exec__strip
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
