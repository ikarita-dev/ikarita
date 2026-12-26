---
type: Part
title: "module ikarita::cli::args::words"
description: "The options of each command, and the usage errors that only the parse of the arguments gives (10a, 10d)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::cli`](../../cli.md) › [module `ikarita::cli::args`](../args.md) › module `ikarita::cli::args::words`

# module `ikarita::cli::args::words`

- Kind: module
- Code: [`src/cli/args/words.rs`](../../../../../../src/cli/args/words.rs)

## What it does

> The options of each command, and the usage errors that only the parse
> of the arguments gives (10a, 10d).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/cli/args/words.rs:4`](../../../../../../src/cli/args/words.rs#L4)
- [module `ikarita::errors`](../../errors.md) · approximate · `use` line, path in the code · [`src/cli/args/words.rs:7`](../../../../../../src/cli/args/words.rs#L7)
- [module `ikarita::messages`](../../messages.md) · approximate · `use` line · [`src/cli/args/words.rs:8`](../../../../../../src/cli/args/words.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__cli__args__words["module words"]:::this
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__cli__args__words -.-> crate__ikarita_model
  crate__ikarita__cli__args__words -.-> crate__ikarita__errors
  crate__ikarita__cli__args__words -.-> crate__ikarita__messages
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
