---
type: Part
title: "module ikarita::setup::probe"
description: "The check of the hooks (11b, D121): for each event, the hook file of the repository must be a regular file that the user can run, and the text `<name> hook <event>` must be in it or in the configuration file of its hook manager."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::probe`

# module `ikarita::setup::probe`

- Kind: module
- Code: [`src/setup/probe.rs`](../../../../../src/setup/probe.rs)

## What it does

> The check of the hooks (11b, D121): for each event, the hook file of
> the repository must be a regular file that the user can run, and the
> text `<name> hook <event>` must be in it or in the configuration file
> of its hook manager. Each event that fails gives the warning
> `hooks-missing`, at each run. A plain search of the bytes, no parse.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/probe.rs:11`](../../../../../src/setup/probe.rs#L11)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/probe.rs:14`](../../../../../src/setup/probe.rs#L14)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/setup/probe.rs:15`](../../../../../src/setup/probe.rs#L15)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/setup/probe.rs:16`](../../../../../src/setup/probe.rs#L16)
- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/probe.rs:13`](../../../../../src/setup/probe.rs#L13)

Indirect: 5 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__output["module output"]:::outside
  crate__ikarita__repository["module repository"]:::outside
  crate__ikarita__setup__install["module install"]
  crate__ikarita__setup__probe["module probe"]:::this
  crate__ikarita__setup__probe -.-> crate__ikarita_model
  crate__ikarita__setup__probe -.-> crate__ikarita__messages
  crate__ikarita__setup__probe -.-> crate__ikarita__output
  crate__ikarita__setup__probe -.-> crate__ikarita__repository
  crate__ikarita__setup__probe -.-> crate__ikarita__setup__install
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
