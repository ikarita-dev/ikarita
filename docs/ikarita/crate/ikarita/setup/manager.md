---
type: Part
title: "module ikarita::setup::manager"
description: "The hook managers that the tool knows (11b, \"The hook managers\"): how the script of a manager is recognised, the configuration files that the check of the hooks reads, the bounded read of a hook or of such a file, and the line that calls the tool."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::manager`

# module `ikarita::setup::manager`

- Kind: module
- Code: [`src/setup/manager.rs`](../../../../../src/setup/manager.rs)

## What it does

> The hook managers that the tool knows (11b, "The hook managers"): how
> the script of a manager is recognised, the configuration files that
> the check of the hooks reads, the bounded read of a hook or of such a
> file, and the line that calls the tool.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../../ikarita-exec.md) · approximate · `use` line · [`src/setup/manager.rs:9`](../../../../../src/setup/manager.rs#L9)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/manager.rs:10`](../../../../../src/setup/manager.rs#L10)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/manager.rs:14`](../../../../../src/setup/manager.rs#L14)
- [module `ikarita::setup::script`](script.md) · approximate · `use` line · [`src/setup/manager.rs:12`](../../../../../src/setup/manager.rs#L12)
- [module `ikarita::setup::search_path`](search_path.md) · approximate · `use` line · [`src/setup/manager.rs:13`](../../../../../src/setup/manager.rs#L13)

Indirect: 17 more parts, through the parts above.

## Used by

- [module `ikarita::setup::kept`](kept.md) · approximate · `use` line · [`src/setup/kept.rs:16`](../../../../../src/setup/kept.rs#L16)
- [module `ikarita::setup::plan`](plan.md) · approximate · `use` line · [`src/setup/plan.rs:14`](../../../../../src/setup/plan.rs#L14)
- [module `ikarita::setup::probe`](probe.md) · approximate · `use` line, path in the code · [`src/setup/probe.rs:17`](../../../../../src/setup/probe.rs#L17)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__setup__kept["module kept"]
  crate__ikarita__setup__manager["module manager"]:::this
  crate__ikarita__setup__plan["module plan"]
  crate__ikarita__setup__probe["module probe"]
  crate__ikarita__setup__script["module script"]
  crate__ikarita__setup__search_Upath["module search_path"]
  crate__ikarita__setup__kept -.-> crate__ikarita__setup__manager
  crate__ikarita__setup__manager -.-> crate__ikarita_exec
  crate__ikarita__setup__manager -.-> crate__ikarita_model
  crate__ikarita__setup__manager -.-> crate__ikarita__messages
  crate__ikarita__setup__manager -.-> crate__ikarita__setup__script
  crate__ikarita__setup__manager -.-> crate__ikarita__setup__search_Upath
  crate__ikarita__setup__plan -.-> crate__ikarita__setup__manager
  crate__ikarita__setup__probe -.-> crate__ikarita__setup__manager
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
