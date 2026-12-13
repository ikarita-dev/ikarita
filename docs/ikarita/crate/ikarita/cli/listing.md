---
type: Part
title: "module ikarita::cli::listing"
description: "The commands of this version of the tool, in one place (10a, \"Help and version\"): the help of the tool lists them, the message of an unknown command names them, and the parse of the arguments knows them."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::cli`](../cli.md) › module `ikarita::cli::listing`

# module `ikarita::cli::listing`

- Kind: module
- Code: [`src/cli/listing.rs`](../../../../../src/cli/listing.rs)

## What it does

> The commands of this version of the tool, in one place (10a, "Help and
> version"): the help of the tool lists them, the message of an unknown
> command names them, and the parse of the arguments knows them. Each
> build step that adds a command adds it here (16c). The texts of the
> setup come with the command `hook` (step 14).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/cli/listing.rs:7`](../../../../../src/cli/listing.rs#L7)
- [module `ikarita::cli::args`](args.md) · approximate · `use` line, path in the code · [`src/cli/listing.rs:9`](../../../../../src/cli/listing.rs#L9)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita::cli::args`](args.md) · approximate · `use` line · [`src/cli/args.rs:6`](../../../../../src/cli/args.rs#L6)
- [module `ikarita::cli::help`](help.md) · approximate · `use` line · [`src/cli/help.rs:8`](../../../../../src/cli/help.rs#L8)
- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/map.rs:169`](../../../../../src/commands/map.rs#L169)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__cli__args["module args"]
  crate__ikarita__cli__help["module help"]
  crate__ikarita__cli__listing["module listing"]:::this
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__cli__args -.-> crate__ikarita__cli__listing
  crate__ikarita__cli__help -.-> crate__ikarita__cli__listing
  crate__ikarita__cli__listing -.-> crate__ikarita_model
  crate__ikarita__cli__listing -.-> crate__ikarita__cli__args
  crate__ikarita__commands -.-> crate__ikarita__cli__listing
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
