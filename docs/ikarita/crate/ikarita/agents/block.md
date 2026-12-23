---
type: Part
title: "module ikarita::agents::block"
description: "The text of the block and its place in a file (D340)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::agents`](../agents.md) › module `ikarita::agents::block`

# module `ikarita::agents::block`

- Kind: module
- Code: [`src/agents/block.rs`](../../../../../src/agents/block.rs)

## What it does

> The text of the block and its place in a file (D340). Pure functions.
>
> The block starts with the line `<!-- <NAME>:start <version> -->` and
> ends with the line `<!-- <NAME>:end -->`. Its version is the version
> of the tool that wrote it: a tool never writes over a block of a newer
> version.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/agents/block.rs:10`](../../../../../src/agents/block.rs#L10)
- [module `ikarita::settings`](../settings.md) · approximate · `use` line, path in the code · [`src/agents/block.rs:12`](../../../../../src/agents/block.rs#L12)
- [module `ikarita::version`](../version.md) · approximate · `use` line, path in the code · [`src/agents/block.rs:13`](../../../../../src/agents/block.rs#L13)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__agents__block["module block"]:::this
  crate__ikarita__settings["module settings"]:::outside
  crate__ikarita__version["module version"]:::outside
  crate__ikarita__agents__block -.-> crate__ikarita_model
  crate__ikarita__agents__block -.-> crate__ikarita__settings
  crate__ikarita__agents__block -.-> crate__ikarita__version
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
