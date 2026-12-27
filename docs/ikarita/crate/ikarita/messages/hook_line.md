---
type: Part
title: "module ikarita::messages::hook_line"
description: "The text that a hook of the repository needs (11b, \"The check of the hooks\"): the line for a hook file and for lefthook and husky, the item of `repos:` for the pre-commit framework, the warning `hook-line-needed` of `hooks` that gives them, and the one short line `hooks-missing` of `map` and `check` (D188)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::hook_line`

# module `ikarita::messages::hook_line`

- Kind: module
- Code: [`src/messages/hook_line.rs`](../../../../../src/messages/hook_line.rs)

## What it does

> The text that a hook of the repository needs (11b, "The check of the
> hooks"): the line for a hook file and for lefthook and husky, the item
> of `repos:` for the pre-commit framework, the warning
> `hook-line-needed` of `hooks` that gives them, and the one short line
> `hooks-missing` of `map` and `check` (D188).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/hook_line.rs:7`](../../../../../src/messages/hook_line.rs#L7)
- [module `ikarita::setup`](../setup.md) · approximate · 1 relation of a part inside · [`src/messages/hook_line.rs:10`](../../../../../src/messages/hook_line.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__messages__hook_Uline["module hook_line"]:::this
  crate__ikarita__setup["module setup"]:::outside
  crate__ikarita__messages__hook_Uline -.-> crate__ikarita_model
  crate__ikarita__messages__hook_Uline -.-> crate__ikarita__setup
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
