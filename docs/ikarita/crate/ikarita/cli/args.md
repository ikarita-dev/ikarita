---
type: Part
title: "module ikarita::cli::args"
description: "The arguments of the tool (10a, \"Options and usage errors\", \"Help and version\"), with its own code, because the help texts and the usage errors are exact (16d)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::cli`](../cli.md) › module `ikarita::cli::args`

# module `ikarita::cli::args`

- Kind: module
- Code: [`src/cli/args.rs`](../../../../../src/cli/args.rs)

## What it does

> The arguments of the tool (10a, "Options and usage errors", "Help and
> version"), with its own code, because the help texts and the usage
> errors are exact (16d). The tool checks the arguments before it runs
> git or reads a file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/cli/args.rs:12`](../../../../../src/cli/args.rs#L12)
- [crate `ikarita-share`](../../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/cli/args.rs:13`](../../../../../src/cli/args.rs#L13)
- [module `ikarita::cli::listing`](listing.md) · approximate · `use` line · [`src/cli/args.rs:6`](../../../../../src/cli/args.rs#L6)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, path in the code · [`src/cli/args.rs:7`](../../../../../src/cli/args.rs#L7)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/cli/args.rs:9`](../../../../../src/cli/args.rs#L9)

## Used by

- [module `ikarita::cli::help`](help.md) · approximate · `use` line, path in the code · [`src/cli/help.rs:7`](../../../../../src/cli/help.rs#L7)
- [module `ikarita::cli::listing`](listing.md) · approximate · `use` line, path in the code · [`src/cli/listing.rs:9`](../../../../../src/cli/listing.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita__cli__args["module args"]:::this
  crate__ikarita__cli__help["module help"]
  crate__ikarita__cli__listing["module listing"]
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__cli__args -.-> crate__ikarita_model
  crate__ikarita__cli__args -.-> crate__ikarita_share
  crate__ikarita__cli__args -.-> crate__ikarita__cli__listing
  crate__ikarita__cli__args -.-> crate__ikarita__errors
  crate__ikarita__cli__args -.-> crate__ikarita__messages
  crate__ikarita__cli__help -.-> crate__ikarita__cli__args
  crate__ikarita__cli__listing -.-> crate__ikarita__cli__args
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
