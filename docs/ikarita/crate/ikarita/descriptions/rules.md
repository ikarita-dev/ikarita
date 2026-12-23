---
type: Part
title: "module ikarita::descriptions::rules"
description: "The line that says how to describe a part (29b, D519): the command, with the path of the part as one word of a shell."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::descriptions`](../descriptions.md) › module `ikarita::descriptions::rules`

# module `ikarita::descriptions::rules`

- Kind: module
- Code: [`src/descriptions/rules.rs`](../../../../../src/descriptions/rules.rs)

## What it does

> The line that says how to describe a part (29b, D519): the command, with
> the path of the part as one word of a shell.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/descriptions/rules.rs:4`](../../../../../src/descriptions/rules.rs#L4)
- [module `ikarita::description_file`](../description_file.md) · approximate · `use` line · [`src/descriptions/rules.rs:6`](../../../../../src/descriptions/rules.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__description_Ufile["module description_file"]:::outside
  crate__ikarita__descriptions__rules["module rules"]:::this
  crate__ikarita__descriptions__rules -.-> crate__ikarita_model
  crate__ikarita__descriptions__rules -.-> crate__ikarita__description_Ufile
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
