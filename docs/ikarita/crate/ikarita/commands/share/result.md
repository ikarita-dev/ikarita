---
type: Part
title: "module ikarita::commands::share::result"
description: "The result of `share` (14c, \"The output\"): five lines of text, or one JSON document."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::commands`](../../commands.md) › [module `ikarita::commands::share`](../share.md) › module `ikarita::commands::share::result`

# module `ikarita::commands::share::result`

- Kind: module
- Code: [`src/commands/share/result.rs`](../../../../../../src/commands/share/result.rs)

## What it does

> The result of `share` (14c, "The output"): five lines of text, or one
> JSON document. The delete token is never printed.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/commands/share/result.rs:4`](../../../../../../src/commands/share/result.rs#L4)
- [module `ikarita::output`](../../output.md) · approximate · `use` line · [`src/commands/share/result.rs:8`](../../../../../../src/commands/share/result.rs#L8)
- [module `ikarita::sharing`](../../sharing.md) · approximate · 1 relation of a part inside · [`src/commands/share/result.rs:9`](../../../../../../src/commands/share/result.rs#L9)
- [module `ikarita::shown`](../../shown.md) · approximate · `use` line · [`src/commands/share/result.rs:10`](../../../../../../src/commands/share/result.rs#L10)
- [module `ikarita::snapshot`](../../snapshot.md) · approximate · `use` line · [`src/commands/share/result.rs:11`](../../../../../../src/commands/share/result.rs#L11)

## Used by

- [module `ikarita::commands::share::list`](list.md) · approximate · `use` line · [`src/commands/share/list.rs:7`](../../../../../../src/commands/share/list.rs#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands__share__list["module list"]
  crate__ikarita__commands__share__result["module result"]:::this
  crate__ikarita__output["module output"]:::outside
  crate__ikarita__sharing["module sharing"]:::outside
  crate__ikarita__shown["module shown"]:::outside
  crate__ikarita__snapshot["module snapshot"]:::outside
  crate__ikarita__commands__share__list -.-> crate__ikarita__commands__share__result
  crate__ikarita__commands__share__result -.-> crate__ikarita_model
  crate__ikarita__commands__share__result -.-> crate__ikarita__output
  crate__ikarita__commands__share__result -.-> crate__ikarita__sharing
  crate__ikarita__commands__share__result -.-> crate__ikarita__shown
  crate__ikarita__commands__share__result -.-> crate__ikarita__snapshot
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
