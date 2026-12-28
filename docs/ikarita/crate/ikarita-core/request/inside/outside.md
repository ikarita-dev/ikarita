---
type: Part
title: "module ikarita-core::request::inside::outside"
description: "Finds who asks an open folder and which files outside it uses, and gives each one its folder."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::outside`

# module `ikarita-core::request::inside::outside`

- Kind: module
- Code: [`crates/core/src/request/inside/outside.rs`](../../../../../../crates/core/src/request/inside/outside.rs)

## What it does

The description file:

> Finds who asks an open folder and which files outside it uses, and gives each one its folder.

Written by claude-code/claude-opus-5-6 on 2026-12-27, for commit b861aef. The code changed after this text.

The doc comment:

> What is around an open folder (33i): who asks it at the left, and at the
> right the files that it uses, each one in its folder.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/outside.rs:6`](../../../../../../crates/core/src/request/inside/outside.rs#L6)
- [module `ikarita-core::request::changed`](../changed.md) · approximate · `use` line · [`crates/core/src/request/inside/outside.rs:10`](../../../../../../crates/core/src/request/inside/outside.rs#L10)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/outside.rs:8`](../../../../../../crates/core/src/request/inside/outside.rs#L8)
- [module `ikarita-core::request::numbers`](../numbers.md) · approximate · `use` line · [`crates/core/src/request/inside/outside.rs:11`](../../../../../../crates/core/src/request/inside/outside.rs#L11)

Indirect: 7 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__changed["module changed"]:::outside
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__outside["module outside"]:::this
  crate__ikarita_core__request__numbers["module numbers"]:::outside
  crate__ikarita_core__request__inside__outside -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__outside -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__inside__outside -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__outside -.-> crate__ikarita_core__request__numbers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
