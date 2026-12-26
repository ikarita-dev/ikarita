---
type: Part
title: "module ikarita-core::local"
description: "The line from a local address to a program of the repository (27c, \"Local addresses\", D441): a string `http://127.0.0.1:<port>` or `http://localhost:<port>` of the code reaches the one program whose start script listens on that port."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::local`

# module `ikarita-core::local`

- Kind: module
- Code: [`crates/core/src/local.rs`](../../../../crates/core/src/local.rs)

## What it does

> The line from a local address to a program of the repository (27c,
> "Local addresses", D441): a string `http://127.0.0.1:<port>` or
> `http://localhost:<port>` of the code reaches the one program whose
> start script listens on that port. The line is approximate: the code
> can reach another address at run time. With no program or with two on
> the port, there is no line.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/local.rs:8`](../../../../crates/core/src/local.rs#L8)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/local.rs:10`](../../../../crates/core/src/local.rs#L10)

Indirect: 29 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · path in the code · [`crates/core/src/build.rs:104`](../../../../crates/core/src/build.rs#L104)

Indirect: 26 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__local["module local"]:::this
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__build -.-> crate__ikarita_core__local
  crate__ikarita_core__local -.-> crate__ikarita_model
  crate__ikarita_core__local -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
