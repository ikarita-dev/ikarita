---
type: Part
title: "module ikarita::proposed"
description: "The proposed part of the template view (23a, \"The proposed part\"; D351): the view opens on one real file part with no description, so the person sees the preview on their own code at once."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::proposed`

# module `ikarita::proposed`

- Kind: module
- Code: [`src/proposed.rs`](../../../../src/proposed.rs)

## What it does

> The proposed part of the template view (23a, "The proposed part";
> D351): the view opens on one real file part with no description, so
> the person sees the preview on their own code at once.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/proposed.rs:12`](../../../../src/proposed.rs#L12)
- [module `ikarita::descriptions`](descriptions.md) · approximate · `use` line · [`src/proposed.rs:14`](../../../../src/proposed.rs#L14)

Indirect: 35 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 1 relation of a part inside · [`src/commands/now.rs:16`](../../../../src/commands/now.rs#L16)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__descriptions["module descriptions"]
  crate__ikarita__proposed["module proposed"]:::this
  crate__ikarita__commands -.-> crate__ikarita__proposed
  crate__ikarita__proposed -.-> crate__ikarita_model
  crate__ikarita__proposed -.-> crate__ikarita__descriptions
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
