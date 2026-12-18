---
type: Part
title: "module ikarita::settings"
description: "The settings file `ikarita.toml` at the root of git (23a, D346): the first settings file of the tool."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::settings`

# module `ikarita::settings`

- Kind: module
- Code: [`src/settings.rs`](../../../../src/settings.rs)

## What it does

> The settings file `ikarita.toml` at the root of git (23a, D346): the
> first settings file of the tool. Its one table `[descriptions]` holds
> the description template (`doc`, `plain` or `custom`) and, for
> `custom`, the text of the template (D353). The tool never needs the
> file; it reads it with the lines of its values, and writes only the
> keys of `[descriptions]`, so each other line and comment stays.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/settings.rs:16`](../../../../src/settings.rs#L16)
- [crate `ikarita-reader-js`](../ikarita-reader-js.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/settings.rs:17`](../../../../src/settings.rs#L17)
- [module `ikarita::errors`](errors.md) · approximate · `use` line · [`src/settings.rs:21`](../../../../src/settings.rs#L21)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, path in the code · [`src/settings.rs:22`](../../../../src/settings.rs#L22)
- [module `ikarita::setup`](setup.md) · approximate · 1 relation of a part inside · [`src/settings.rs:23`](../../../../src/settings.rs#L23)

Indirect: 30 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · path in the code · [`src/commands.rs:122`](../../../../src/commands.rs#L122)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js("crate ikarita-reader-js · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__errors["module errors"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__settings["module settings"]:::this
  crate__ikarita__setup["module setup"]
  crate__ikarita__commands -.-> crate__ikarita__settings
  crate__ikarita__settings -.-> crate__ikarita_model
  crate__ikarita__settings -.-> crate__ikarita_reader_js
  crate__ikarita__settings -.-> crate__ikarita__errors
  crate__ikarita__settings -.-> crate__ikarita__messages
  crate__ikarita__settings -.-> crate__ikarita__setup
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_reader_js("crate ikarita-reader-js · library"):::outside
  subgraph crate__ikarita__settings ["module settings"]
    crate__ikarita__settings__custom["module custom"]
  end
  crate__ikarita__settings__custom -.-> crate__ikarita_reader_js
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::settings::custom`](settings/custom.md) · The rules of the text of a custom template (23a, "Custom"; D353). · uses 1, used by 0
