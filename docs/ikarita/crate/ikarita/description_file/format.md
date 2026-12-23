---
type: Part
title: "module ikarita::description_file::format"
description: "The written form of a description file (29a, \"The written form and the round trip\"; D514): TOML that the tool reads, and writes in one form only, so that a write of a read gives the same bytes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::description_file`](../description_file.md) › module `ikarita::description_file::format`

# module `ikarita::description_file::format`

- Kind: module
- Code: [`src/description_file/format.rs`](../../../../../src/description_file/format.rs)

## What it does

> The written form of a description file (29a, "The written form and the round trip"; D514): TOML that the tool reads, and writes in one form only, so that a write of a read gives the same bytes.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/description_file/format.rs:5`](../../../../../src/description_file/format.rs#L5)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/description_file/format.rs:6`](../../../../../src/description_file/format.rs#L6)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/description_file/format.rs:9`](../../../../../src/description_file/format.rs#L9)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/description_file/format.rs:10`](../../../../../src/description_file/format.rs#L10)

## Used by

- [module `ikarita::description_file::edit`](edit.md) · approximate · `use` line · [`src/description_file/edit.rs:10`](../../../../../src/description_file/edit.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__description_Ufile__edit["module edit"]
  crate__ikarita__description_Ufile__format["module format"]:::this
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__description_Ufile__edit -.-> crate__ikarita__description_Ufile__format
  crate__ikarita__description_Ufile__format -.-> crate__ikarita_core
  crate__ikarita__description_Ufile__format -.-> crate__ikarita_model
  crate__ikarita__description_Ufile__format -.-> crate__ikarita__errors
  crate__ikarita__description_Ufile__format -.-> crate__ikarita__messages
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
