---
type: Part
title: "module ikarita::commands::open::result"
description: "The result of `open` (10c, \"The text output\"; 10d, `open`): the text lines, or one JSON document."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::commands`](../../commands.md) › [module `ikarita::commands::open`](../open.md) › module `ikarita::commands::open::result`

# module `ikarita::commands::open::result`

- Kind: module
- Code: [`src/commands/open/result.rs`](../../../../../../src/commands/open/result.rs)

## What it does

> The result of `open` (10c, "The text output"; 10d, `open`): the text
> lines, or one JSON document.

## Entry points and pages

None.

## Uses

- [module `ikarita::history`](../../history.md) · approximate · `use` line · [`src/commands/open/result.rs:9`](../../../../../../src/commands/open/result.rs#L9)
- [module `ikarita::output`](../../output.md) · approximate · `use` line · [`src/commands/open/result.rs:10`](../../../../../../src/commands/open/result.rs#L10)
- [module `ikarita::shown`](../../shown.md) · approximate · `use` line · [`src/commands/open/result.rs:11`](../../../../../../src/commands/open/result.rs#L11)
- [module `ikarita::snapshot`](../../snapshot.md) · approximate · `use` line, path in the code · [`src/commands/open/result.rs:12`](../../../../../../src/commands/open/result.rs#L12)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__commands__open__result["module result"]:::this
  crate__ikarita__history["module history"]:::outside
  crate__ikarita__output["module output"]:::outside
  crate__ikarita__shown["module shown"]:::outside
  crate__ikarita__snapshot["module snapshot"]:::outside
  crate__ikarita__commands__open__result -.-> crate__ikarita__history
  crate__ikarita__commands__open__result -.-> crate__ikarita__output
  crate__ikarita__commands__open__result -.-> crate__ikarita__shown
  crate__ikarita__commands__open__result -.-> crate__ikarita__snapshot
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
