---
type: Part
title: "module ikarita::messages::settings"
description: "The messages of the settings file `<name>.toml` (D346, D590, D594) and of the local server."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::settings`

# module `ikarita::messages::settings`

- Kind: module
- Code: [`src/messages/settings.rs`](../../../../../src/messages/settings.rs)

## What it does

> The messages of the settings file `<name>.toml` (D346, D590, D594) and
> of the local server.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/settings.rs:4`](../../../../../src/messages/settings.rs#L4)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, path in the code · [`src/messages/settings.rs:7`](../../../../../src/messages/settings.rs#L7)
- [module `ikarita::serve`](../serve.md) · approximate · 1 relation of a part inside · [`src/messages/settings.rs:8`](../../../../../src/messages/settings.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__settings["module settings"]:::this
  crate__ikarita__serve["module serve"]:::outside
  crate__ikarita__messages__settings -.-> crate__ikarita_model
  crate__ikarita__messages__settings -.-> crate__ikarita__errors
  crate__ikarita__messages__settings -.-> crate__ikarita__serve
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
