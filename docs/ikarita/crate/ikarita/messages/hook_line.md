---
type: Part
title: "module ikarita::messages::hook_line"
description: "The text that a hook of the repository needs (11b, \"The check of the hooks\"): the line for a hook file and for lefthook and husky, the item of `repos:` for the pre-commit framework, and the warning `hooks-missing` that gives them."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::hook_line`

# module `ikarita::messages::hook_line`

- Kind: module
- Code: [`src/messages/hook_line.rs`](../../../../../src/messages/hook_line.rs)

## What it does

> The text that a hook of the repository needs (11b, "The check of the
> hooks"): the line for a hook file and for lefthook and husky, the item
> of `repos:` for the pre-commit framework, and the warning
> `hooks-missing` that gives them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/hook_line.rs:6`](../../../../../src/messages/hook_line.rs#L6)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__messages__hook_Uline["module hook_line"]:::this
  crate__ikarita__messages__hook_Uline -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
