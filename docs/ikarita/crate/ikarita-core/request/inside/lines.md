---
type: Part
title: "module ikarita-core::request::inside::lines"
description: "Decides which lines of an open folder show, which word each one has, and which ones stay quiet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::lines`

# module `ikarita-core::request::inside::lines`

- Kind: module
- Code: [`crates/core/src/request/inside/lines.rs`](../../../../../../crates/core/src/request/inside/lines.rs)

## What it does

The description file:

> Decides which lines of an open folder show, which word each one has, and which ones stay quiet.

Written by claude-code/claude-opus-5-6 on 2026-12-27, for commit b861aef. The code changed after this text.

The doc comment:

> The lines of the picture of a folder (33i): between the rows, and from
> the rows to the tables and the services.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/lines.rs:6`](../../../../../../crates/core/src/request/inside/lines.rs#L6)
- [module `ikarita-core::flow`](../../flow.md) · approximate · `use` line · [`crates/core/src/request/inside/lines.rs:10`](../../../../../../crates/core/src/request/inside/lines.rs#L10)
- [module `ikarita-core::request::folders`](../folders.md) · approximate · `use` line · [`crates/core/src/request/inside/lines.rs:12`](../../../../../../crates/core/src/request/inside/lines.rs#L12)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/lines.rs:8`](../../../../../../crates/core/src/request/inside/lines.rs#L8)
- [module `ikarita-core::request::inside::words`](words.md) · approximate · `use` line · [`crates/core/src/request/inside/lines.rs:9`](../../../../../../crates/core/src/request/inside/lines.rs#L9)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::inside::cards`](cards.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/cards.rs:10`](../../../../../../crates/core/src/request/inside/cards.rs#L10)
- [module `ikarita-core::request::inside::joins`](joins.md) · approximate · `use` line · [`crates/core/src/request/inside/joins.rs:10`](../../../../../../crates/core/src/request/inside/joins.rs#L10)
- [module `ikarita-core::request::inside::stores`](stores.md) · approximate · `use` line · [`crates/core/src/request/inside/stores.rs:9`](../../../../../../crates/core/src/request/inside/stores.rs#L9)
- [module `ikarita-core::request::inside::tables`](tables.md) · approximate · `use` line · [`crates/core/src/request/inside/tables.rs:10`](../../../../../../crates/core/src/request/inside/tables.rs#L10)
- [module `ikarita-core::request::inside::words`](words.md) · approximate · `use` line · [`crates/core/src/request/inside/words.rs:7`](../../../../../../crates/core/src/request/inside/words.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow["module flow"]:::outside
  crate__ikarita_core__request__folders["module folders"]:::outside
  crate__ikarita_core__request__inside__cards["module cards"]
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__joins["module joins"]
  crate__ikarita_core__request__inside__lines["module lines"]:::this
  crate__ikarita_core__request__inside__stores["module stores"]
  crate__ikarita_core__request__inside__tables["module tables"]
  crate__ikarita_core__request__inside__words["module words"]
  crate__ikarita_core__request__inside__cards -.-> crate__ikarita_core__request__inside__lines
  crate__ikarita_core__request__inside__joins -.-> crate__ikarita_core__request__inside__lines
  crate__ikarita_core__request__inside__lines -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__lines -.-> crate__ikarita_core__flow
  crate__ikarita_core__request__inside__lines -.-> crate__ikarita_core__request__folders
  crate__ikarita_core__request__inside__lines -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__lines -.-> crate__ikarita_core__request__inside__words
  crate__ikarita_core__request__inside__stores -.-> crate__ikarita_core__request__inside__lines
  crate__ikarita_core__request__inside__tables -.-> crate__ikarita_core__request__inside__lines
  crate__ikarita_core__request__inside__words -.-> crate__ikarita_core__request__inside__lines
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
