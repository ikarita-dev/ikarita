---
type: Part
title: "module ikarita::messages::describe_words"
description: "The lines that `describe` prints on standard output (29b)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::describe_words`

# module `ikarita::messages::describe_words`

- Kind: module
- Code: [`src/messages/describe_words.rs`](../../../../../src/messages/describe_words.rs)

## What it does

> The lines that `describe` prints on standard output (29b).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/describe_words.rs:3`](../../../../../src/messages/describe_words.rs#L3)
- [module `ikarita::shown`](../shown.md) · approximate · `use` line · [`src/messages/describe_words.rs:5`](../../../../../src/messages/describe_words.rs#L5)

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/describe.rs:19`](../../../../../src/commands/describe.rs#L19)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__messages__describe_Uwords["module describe_words"]:::this
  crate__ikarita__shown["module shown"]:::outside
  crate__ikarita__commands -.-> crate__ikarita__messages__describe_Uwords
  crate__ikarita__messages__describe_Uwords -.-> crate__ikarita_model
  crate__ikarita__messages__describe_Uwords -.-> crate__ikarita__shown
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
