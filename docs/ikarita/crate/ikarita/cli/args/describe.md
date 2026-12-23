---
type: Part
title: "module ikarita::cli::args::describe"
description: "The arguments of `describe` (29b, D521): a part and a text, or one option that says what to do."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::cli`](../../cli.md) › [module `ikarita::cli::args`](../args.md) › module `ikarita::cli::args::describe`

# module `ikarita::cli::args::describe`

- Kind: module
- Code: [`src/cli/args/describe.rs`](../../../../../../src/cli/args/describe.rs)

## What it does

> The arguments of `describe` (29b, D521): a part and a text, or one option that says what to do.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/cli/args/describe.rs:3`](../../../../../../src/cli/args/describe.rs#L3)
- [module `ikarita::errors`](../../errors.md) · approximate · `use` line · [`src/cli/args/describe.rs:5`](../../../../../../src/cli/args/describe.rs#L5)
- [module `ikarita::messages`](../../messages.md) · approximate · `use` line · [`src/cli/args/describe.rs:6`](../../../../../../src/cli/args/describe.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__cli__args__describe["module describe"]:::this
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__cli__args__describe -.-> crate__ikarita_model
  crate__ikarita__cli__args__describe -.-> crate__ikarita__errors
  crate__ikarita__cli__args__describe -.-> crate__ikarita__messages
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
