---
type: Part
title: "module ikarita::serve::signs"
description: "The signs of life of the pages of the local server (23c): each open page asks for something at least one time in a minute."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::serve`](../serve.md) › module `ikarita::serve::signs`

# module `ikarita::serve::signs`

- Kind: module
- Code: [`src/serve/signs.rs`](../../../../../src/serve/signs.rs)

## What it does

> The signs of life of the pages of the local server (23c): each open page
> asks for something at least one time in a minute. A server with no
> terminal stops some time after the last sign.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 3 relations of parts inside · [`src/commands/open/background.rs:19`](../../../../../src/commands/open/background.rs#L19)
- [module `ikarita::messages`](../messages.md) · approximate · 1 relation of a part inside · [`src/messages/settings.rs:8`](../../../../../src/messages/settings.rs#L8)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/routes.rs:12`](../../../../../src/serve/routes.rs#L12)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__serve__routes["module routes"]
  crate__ikarita__serve__signs["module signs"]:::this
  crate__ikarita__commands -.-> crate__ikarita__serve__signs
  crate__ikarita__messages -.-> crate__ikarita__serve__signs
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__signs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
