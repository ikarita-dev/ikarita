---
type: Part
title: "module ikarita::settings"
description: "The settings file `<name>.toml` at the root of git (D346, D594): its one table `[descriptions]` holds `required`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::settings`

# module `ikarita::settings`

- Kind: module
- Code: [`src/settings.rs`](../../../../src/settings.rs)

## What it does

> The settings file `<name>.toml` at the root of git (D346, D594): its
> one table `[descriptions]` holds `required`. The tool never needs the
> file, and never writes it.

## Entry points and pages

None.

## Uses

- [module `ikarita::errors`](errors.md) · approximate · `use` line · [`src/settings.rs:13`](../../../../src/settings.rs#L13)
- [module `ikarita::guarded`](guarded.md) · approximate · `use` line · [`src/settings.rs:14`](../../../../src/settings.rs#L14)
- [module `ikarita::messages`](messages.md) · approximate · `use` line · [`src/settings.rs:16`](../../../../src/settings.rs#L16)
- [module `ikarita::output`](output.md) · approximate · `use` line · [`src/settings.rs:18`](../../../../src/settings.rs#L18)

Indirect: 48 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/check.rs:24`](../../../../src/commands/check.rs#L24)

Indirect: 28 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__commands["module commands"]
  crate__ikarita__errors["module errors"]
  crate__ikarita__guarded["module guarded"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__output["module output"]
  crate__ikarita__settings["module settings"]:::this
  crate__ikarita__commands -.-> crate__ikarita__settings
  crate__ikarita__settings -.-> crate__ikarita__errors
  crate__ikarita__settings -.-> crate__ikarita__guarded
  crate__ikarita__settings -.-> crate__ikarita__messages
  crate__ikarita__settings -.-> crate__ikarita__output
  classDef this stroke-width:3px
```
