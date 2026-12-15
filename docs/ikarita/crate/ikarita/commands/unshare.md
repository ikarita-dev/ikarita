---
type: Part
title: "module ikarita::commands::unshare"
description: "`<name> unshare <link or identifier>` (14c, \"ikarita unshare\"): deletes a share now with the delete token of the record."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::unshare`

# module `ikarita::commands::unshare`

- Kind: module
- Code: [`src/commands/unshare.rs`](../../../../../src/commands/unshare.rs)

## What it does

> `<name> unshare <link or identifier>` (14c, "ikarita unshare"): deletes
> a share now with the delete token of the record. It needs no
> repository.

## Entry points and pages

None.

## Uses

- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/commands/unshare.rs:8`](../../../../../src/commands/unshare.rs#L8)
- [module `ikarita::history`](../history.md) · approximate · 1 relation of a part inside · [`src/commands/unshare.rs:10`](../../../../../src/commands/unshare.rs#L10)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/commands/unshare.rs:11`](../../../../../src/commands/unshare.rs#L11)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/commands/unshare.rs:12`](../../../../../src/commands/unshare.rs#L12)
- [module `ikarita::sharing`](../sharing.md) · approximate · 4 relations of parts inside · [`src/commands/unshare.rs:13`](../../../../../src/commands/unshare.rs#L13)

## Used by

- [module `ikarita::cli`](../cli.md) · approximate · `use` line · [`src/cli.rs:16`](../../../../../src/cli.rs#L16)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__cli["module cli"]:::outside
  crate__ikarita__commands__unshare["module unshare"]:::this
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__history["module history"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__output["module output"]:::outside
  crate__ikarita__sharing["module sharing"]:::outside
  crate__ikarita__cli -.-> crate__ikarita__commands__unshare
  crate__ikarita__commands__unshare -.-> crate__ikarita__errors
  crate__ikarita__commands__unshare -.-> crate__ikarita__history
  crate__ikarita__commands__unshare -.-> crate__ikarita__messages
  crate__ikarita__commands__unshare -.-> crate__ikarita__output
  crate__ikarita__commands__unshare -.-> crate__ikarita__sharing
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
