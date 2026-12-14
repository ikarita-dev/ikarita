---
type: Part
title: "module ikarita::messages::skill"
description: "The messages of `skill` (10d, \"The messages of skill\"), and the note `skill-outdated` of `map` and `open`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::skill`

# module `ikarita::messages::skill`

- Kind: module
- Code: [`src/messages/skill.rs`](../../../../../src/messages/skill.rs)

## What it does

> The messages of `skill` (10d, "The messages of skill"), and the note
> `skill-outdated` of `map` and `open`. Each path is absolute (10a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/skill.rs:7`](../../../../../src/messages/skill.rs#L7)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, path in the code · [`src/messages/skill.rs:10`](../../../../../src/messages/skill.rs#L10)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__skill["module skill"]:::this
  crate__ikarita__messages__skill -.-> crate__ikarita_model
  crate__ikarita__messages__skill -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
