---
type: Part
title: "module ikarita::settings"
description: "The settings file `<name>.toml` at the root of git (23a, D346): the first settings file of the tool."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::settings`

# module `ikarita::settings`

- Kind: module
- Code: [`src/settings.rs`](../../../../src/settings.rs)

## What it does

> The settings file `<name>.toml` at the root of git (23a, D346): the
> first settings file of the tool. Its one table `[descriptions]` holds
> the description template (`doc`, `plain`, `custom` or `file`) and, for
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
- [module `ikarita::output`](output.md) · approximate · `use` line · [`src/settings.rs:23`](../../../../src/settings.rs#L23)
- [module `ikarita::setup`](setup.md) · approximate · 1 relation of a part inside · [`src/settings.rs:24`](../../../../src/settings.rs#L24)

Indirect: 33 more parts, through the parts above.

## Used by

- [module `ikarita::agents`](agents.md) · approximate · `use` line, and 1 relation of a part inside · [`src/agents.rs:25`](../../../../src/agents.rs#L25)
- [module `ikarita::commands`](commands.md) · approximate · path in the code, and 5 relations of parts inside · [`src/commands.rs:138`](../../../../src/commands.rs#L138)
- [module `ikarita::descriptions`](descriptions.md) · approximate · `use` line, path in the code · [`src/descriptions.rs:28`](../../../../src/descriptions.rs#L28)
- [module `ikarita::hook`](hook.md) · approximate · 2 relations of parts inside · [`src/hook/agents.rs:15`](../../../../src/hook/agents.rs#L15)
- [module `ikarita::serve`](serve.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:14`](../../../../src/serve/routes.rs#L14)
- [module `ikarita::snapshot`](snapshot.md) · approximate · path in the code · [`src/snapshot.rs:151`](../../../../src/snapshot.rs#L151)

Indirect: 12 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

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
