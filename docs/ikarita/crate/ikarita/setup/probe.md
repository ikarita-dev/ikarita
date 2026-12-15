---
type: Part
title: "module ikarita::setup::probe"
description: "The check of the hooks (11b, D121): for each event, the hook file of the repository must be a regular file that the user can run, and it, or a configuration file of its hook manager, must call the tool (see `manager::calls`)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::probe`

# module `ikarita::setup::probe`

- Kind: module
- Code: [`src/setup/probe.rs`](../../../../../src/setup/probe.rs)

## What it does

> The check of the hooks (11b, D121): for each event, the hook file of
> the repository must be a regular file that the user can run, and it,
> or a configuration file of its hook manager, must call the tool (see
> `manager::calls`). Each event that fails gives the warning
> `hooks-missing`, at each run. A search of the lines, no parse; each
> file is read with a limit, never a FIFO or a device.

## Entry points and pages

None.

## Uses

- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/probe.rs:13`](../../../../../src/setup/probe.rs#L13)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/setup/probe.rs:14`](../../../../../src/setup/probe.rs#L14)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/setup/probe.rs:15`](../../../../../src/setup/probe.rs#L15)
- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/probe.rs:11`](../../../../../src/setup/probe.rs#L11)
- [module `ikarita::setup::manager`](manager.md) · approximate · `use` line, path in the code · [`src/setup/probe.rs:12`](../../../../../src/setup/probe.rs#L12)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/install.rs:18`](../../../../../src/setup/install.rs#L18)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__output["module output"]:::outside
  crate__ikarita__repository["module repository"]:::outside
  crate__ikarita__setup__install["module install"]
  crate__ikarita__setup__manager["module manager"]
  crate__ikarita__setup__probe["module probe"]:::this
  crate__ikarita__setup__install -.-> crate__ikarita__setup__probe
  crate__ikarita__setup__probe -.-> crate__ikarita__messages
  crate__ikarita__setup__probe -.-> crate__ikarita__output
  crate__ikarita__setup__probe -.-> crate__ikarita__repository
  crate__ikarita__setup__probe -.-> crate__ikarita__setup__install
  crate__ikarita__setup__probe -.-> crate__ikarita__setup__manager
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
