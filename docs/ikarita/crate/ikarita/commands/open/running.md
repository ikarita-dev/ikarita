---
type: Part
title: "module ikarita::commands::open::running"
description: "The server with no terminal that runs for a repository (23c): its port and its key are in one file beside the page in the cache folder, which only this user can read."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::commands`](../../commands.md) › [module `ikarita::commands::open`](../open.md) › module `ikarita::commands::open::running`

# module `ikarita::commands::open::running`

- Kind: module
- Code: [`src/commands/open/running.rs`](../../../../../../src/commands/open/running.rs)

## What it does

> The server with no terminal that runs for a repository (23c): its port and
> its key are in one file beside the page in the cache folder, which only
> this user can read. The next `open` of the repository stops it with them.
> An old file does no harm: the tool never stops a process by its number, and
> a program that is not this server gets a request with a key of no use.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/commands/open/running.rs:13`](../../../../../../src/commands/open/running.rs#L13)
- [module `ikarita::commands::open::page_file`](page_file.md) · approximate · `use` line · [`src/commands/open/running.rs:15`](../../../../../../src/commands/open/running.rs#L15)
- [module `ikarita::serve`](../../serve.md) · approximate · `use` line, and 1 relation of a part inside · [`src/commands/open/running.rs:17`](../../../../../../src/commands/open/running.rs#L17)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita::commands::open::background`](background.md) · approximate · `use` line · [`src/commands/open/background.rs:15`](../../../../../../src/commands/open/background.rs#L15)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands__open__background["module background"]
  crate__ikarita__commands__open__page_Ufile["module page_file"]
  crate__ikarita__commands__open__running["module running"]:::this
  crate__ikarita__serve["module serve"]:::outside
  crate__ikarita__commands__open__background -.-> crate__ikarita__commands__open__running
  crate__ikarita__commands__open__running -.-> crate__ikarita_model
  crate__ikarita__commands__open__running -.-> crate__ikarita__commands__open__page_Ufile
  crate__ikarita__commands__open__running -.-> crate__ikarita__serve
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
