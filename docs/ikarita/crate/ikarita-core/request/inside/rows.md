---
type: Part
title: "module ikarita-core::request::inside::rows"
description: "Puts the files of an open folder in the order of the flow, with the ones of the folders in it while there is room."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::rows`

# module `ikarita-core::request::inside::rows`

- Kind: module
- Code: [`crates/core/src/request/inside/rows.rs`](../../../../../../crates/core/src/request/inside/rows.rs)

## What it does

The description file:

> Puts the files of an open folder in the order of the flow, with the ones of the folders in it while there is room.

Written by claude-code/claude-opus-5-6 on 2026-12-27, for commit b861aef. The code changed after this text.

The doc comment:

> The rows of an open folder: its files in the order of the flow, and the
> files of each folder in it while there is room.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/rows.rs:6`](../../../../../../crates/core/src/request/inside/rows.rs#L6)
- [module `ikarita-core::request::changed`](../changed.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/rows.rs:10`](../../../../../../crates/core/src/request/inside/rows.rs#L10)
- [module `ikarita-core::request::folders`](../folders.md) · approximate · `use` line · [`crates/core/src/request/inside/rows.rs:11`](../../../../../../crates/core/src/request/inside/rows.rs#L11)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/rows.rs:8`](../../../../../../crates/core/src/request/inside/rows.rs#L8)
- [module `ikarita-core::request::numbers`](../numbers.md) · approximate · `use` line · [`crates/core/src/request/inside/rows.rs:12`](../../../../../../crates/core/src/request/inside/rows.rs#L12)

Indirect: 6 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__changed["module changed"]:::outside
  crate__ikarita_core__request__folders["module folders"]:::outside
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__rows["module rows"]:::this
  crate__ikarita_core__request__numbers["module numbers"]:::outside
  crate__ikarita_core__request__inside__rows -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__rows -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__inside__rows -.-> crate__ikarita_core__request__folders
  crate__ikarita_core__request__inside__rows -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__rows -.-> crate__ikarita_core__request__numbers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
