---
type: Part
title: "module ikarita::descriptions::rules"
description: "Where and how to write the description of a part, in one short sentence for each kind of each reader (D328, `15`)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::descriptions`](../descriptions.md) › module `ikarita::descriptions::rules`

# module `ikarita::descriptions::rules`

- Kind: module
- Code: [`src/descriptions/rules.rs`](../../../../../src/descriptions/rules.rs)

## What it does

> Where and how to write the description of a part, in one short
> sentence for each kind of each reader (D328, `15`). The skill gives
> the whole rule of each language.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/descriptions/rules.rs:5`](../../../../../src/descriptions/rules.rs#L5)
- [module `ikarita::messages`](../messages.md) · approximate · path in the code · [`src/descriptions/rules.rs:12`](../../../../../src/descriptions/rules.rs#L12)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__descriptions__rules["module rules"]:::this
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__descriptions__rules -.-> crate__ikarita_model
  crate__ikarita__descriptions__rules -.-> crate__ikarita__messages
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
