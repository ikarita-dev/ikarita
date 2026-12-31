---
type: Part
title: "module ikarita-core::request::inside::asks"
description: "Collects what all the files of an open folder ask: the tables, the services, and the file outside through which each one comes."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::asks`

# module `ikarita-core::request::inside::asks`

- Kind: module
- Code: [`crates/core/src/request/inside/asks.rs`](../../../../../../crates/core/src/request/inside/asks.rs)

## What it does

The description file:

> Collects what all the files of an open folder ask: the tables, the services, and the file outside through which each one comes.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit db30a81. The code changed after this text.

The doc comment:

> What the code of an open folder asks, also in the files with no row and
> through the files outside of it (33i): the tables and the services, each
> with the files that ask it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/asks.rs:7`](../../../../../../crates/core/src/request/inside/asks.rs#L7)
- [module `ikarita-core::reach`](../../reach.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/asks.rs:10`](../../../../../../crates/core/src/request/inside/asks.rs#L10)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/asks.rs:9`](../../../../../../crates/core/src/request/inside/asks.rs#L9)
- [module `ikarita-core::request::work`](../work.md) · approximate · `use` line · [`crates/core/src/request/inside/asks.rs:11`](../../../../../../crates/core/src/request/inside/asks.rs#L11)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/files.rs:7`](../../../../../../crates/core/src/request/inside/files.rs#L7)
- [module `ikarita-core::request::repository`](../repository.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/repository/tables.rs:12`](../../../../../../crates/core/src/request/repository/tables.rs#L12)

Indirect: 12 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__reach["module reach"]:::outside
  crate__ikarita_core__request__inside__asks["module asks"]:::this
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__repository["module repository"]:::outside
  crate__ikarita_core__request__work["module work"]:::outside
  crate__ikarita_core__request__inside__asks -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__asks -.-> crate__ikarita_core__reach
  crate__ikarita_core__request__inside__asks -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__asks -.-> crate__ikarita_core__request__work
  crate__ikarita_core__request__inside__files -.-> crate__ikarita_core__request__inside__asks
  crate__ikarita_core__request__repository -.-> crate__ikarita_core__request__inside__asks
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
