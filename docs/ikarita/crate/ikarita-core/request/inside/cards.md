---
type: Part
title: "module ikarita-core::request::inside::cards"
description: "Keeps each relation of the files of an open folder that its picture does not draw, so the card names it and Impact counts it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::cards`

# module `ikarita-core::request::inside::cards`

- Kind: module
- Code: [`crates/core/src/request/inside/cards.rs`](../../../../../../crates/core/src/request/inside/cards.rs)

## What it does

The description file:

> Keeps each relation of the files of an open folder that its picture does not draw, so the card names it and Impact counts it.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit 07e99ea. The code changed after this text.

The doc comment:

> The lines that an open folder does not show at rest (33i): each file
> keeps each part that it uses and each part that uses it, also a part with
> no box. The card names them and Impact counts them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/cards.rs:7`](../../../../../../crates/core/src/request/inside/cards.rs#L7)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/cards.rs:9`](../../../../../../crates/core/src/request/inside/cards.rs#L9)
- [module `ikarita-core::request::inside::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/cards.rs:10`](../../../../../../crates/core/src/request/inside/cards.rs#L10)

Indirect: 22 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__inside__cards["module cards"]:::this
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__lines["module lines"]
  crate__ikarita_core__request__inside__cards -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__cards -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__cards -.-> crate__ikarita_core__request__inside__lines
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
