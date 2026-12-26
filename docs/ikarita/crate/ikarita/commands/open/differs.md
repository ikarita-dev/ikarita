---
type: Part
title: "module ikarita::commands::open::differs"
description: "What each address does now that it did not do before, for one change of the page of the local server (36b): made when the person selects the change, and kept while the server runs."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::commands`](../../commands.md) › [module `ikarita::commands::open`](../open.md) › module `ikarita::commands::open::differs`

# module `ikarita::commands::open::differs`

- Kind: module
- Code: [`src/commands/open/differs.rs`](../../../../../../src/commands/open/differs.rs)

## What it does

> What each address does now that it did not do before, for one change of the page of the local server (36b): made when the person selects the change, and kept while the server runs.
>
> No snapshot has it, as the reasons (36a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../../ikarita-core.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/open/differs.rs:9`](../../../../../../src/commands/open/differs.rs#L9)
- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/commands/open/differs.rs:10`](../../../../../../src/commands/open/differs.rs#L10)
- [module `ikarita::commands::now`](../now.md) · approximate · `use` line · [`src/commands/open/differs.rs:13`](../../../../../../src/commands/open/differs.rs#L13)
- [module `ikarita::history`](../../history.md) · approximate · `use` line · [`src/commands/open/differs.rs:14`](../../../../../../src/commands/open/differs.rs#L14)
- [module `ikarita::unread_json`](../../unread_json.md) · approximate · `use` line · [`src/commands/open/differs.rs:15`](../../../../../../src/commands/open/differs.rs#L15)

## Used by

- [module `ikarita::commands::open::served`](served.md) · approximate · `use` line, path in the code · [`src/commands/open/served.rs:11`](../../../../../../src/commands/open/served.rs#L11)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands__now["module now"]:::outside
  crate__ikarita__commands__open__differs["module differs"]:::this
  crate__ikarita__commands__open__served["module served"]
  crate__ikarita__history["module history"]:::outside
  crate__ikarita__unread_Ujson["module unread_json"]:::outside
  crate__ikarita__commands__open__differs -.-> crate__ikarita_core
  crate__ikarita__commands__open__differs -.-> crate__ikarita_model
  crate__ikarita__commands__open__differs -.-> crate__ikarita__commands__now
  crate__ikarita__commands__open__differs -.-> crate__ikarita__history
  crate__ikarita__commands__open__differs -.-> crate__ikarita__unread_Ujson
  crate__ikarita__commands__open__served -.-> crate__ikarita__commands__open__differs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
