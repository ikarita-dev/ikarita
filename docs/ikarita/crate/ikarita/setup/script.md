---
type: Part
title: "module ikarita::setup::script"
description: "The hook script (11b, \"The hook scripts\"): one text for each event, with the absolute path of the binary that wrote it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::script`

# module `ikarita::setup::script`

- Kind: module
- Code: [`src/setup/script.rs`](../../../../../src/setup/script.rs)

## What it does

> The hook script (11b, "The hook scripts"): one text for each event,
> with the absolute path of the binary that wrote it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/script.rs:7`](../../../../../src/setup/script.rs#L7)
- [module `ikarita::commands`](../commands.md) · approximate · `use` line · [`src/setup/script.rs:10`](../../../../../src/setup/script.rs#L10)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/script.rs:11`](../../../../../src/setup/script.rs#L11)
- [module `ikarita::setup::search_path`](search_path.md) · approximate · `use` line · [`src/setup/script.rs:9`](../../../../../src/setup/script.rs#L9)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita::setup::driver`](driver.md) · approximate · `use` line · [`src/setup/driver.rs:20`](../../../../../src/setup/driver.rs#L20)
- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/install.rs:20`](../../../../../src/setup/install.rs#L20)
- [module `ikarita::setup::manager`](manager.md) · approximate · `use` line · [`src/setup/manager.rs:12`](../../../../../src/setup/manager.rs#L12)
- [module `ikarita::setup::plan`](plan.md) · approximate · `use` line · [`src/setup/plan.rs:15`](../../../../../src/setup/plan.rs#L15)
- [module `ikarita::setup::shared`](shared.md) · approximate · `use` line · [`src/setup/shared.rs:19`](../../../../../src/setup/shared.rs#L19)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__setup__driver["module driver"]
  crate__ikarita__setup__install["module install"]
  crate__ikarita__setup__manager["module manager"]
  crate__ikarita__setup__plan["module plan"]
  crate__ikarita__setup__script["module script"]:::this
  crate__ikarita__setup__search_Upath["module search_path"]
  crate__ikarita__setup__shared["module shared"]
  crate__ikarita__setup__driver -.-> crate__ikarita__setup__script
  crate__ikarita__setup__install -.-> crate__ikarita__setup__script
  crate__ikarita__setup__manager -.-> crate__ikarita__setup__script
  crate__ikarita__setup__plan -.-> crate__ikarita__setup__script
  crate__ikarita__setup__script -.-> crate__ikarita_model
  crate__ikarita__setup__script -.-> crate__ikarita__commands
  crate__ikarita__setup__script -.-> crate__ikarita__messages
  crate__ikarita__setup__script -.-> crate__ikarita__setup__search_Upath
  crate__ikarita__setup__shared -.-> crate__ikarita__setup__script
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
