---
type: Part
title: "module ikarita::setup::search_path"
description: "The search of a program by the texts that git runs with `sh` (11b, D1082): the hook scripts, the line of a hook manager and the merge driver."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::search_path`

# module `ikarita::setup::search_path`

- Kind: module
- Code: [`src/setup/search_path.rs`](../../../../../src/setup/search_path.rs)

## What it does

> The search of a program by the texts that git runs with `sh` (11b,
> D1082): the hook scripts, the line of a hook manager and the merge driver.
> A file of the repository must not run as the tool at each commit. So the
> texts first take out each folder of the `PATH` that is empty or relative,
> or that is in the repository (`npm run` puts
> `<repository>/node_modules/.bin` there), as `ikarita_exec::search_path`
> does. The result of `command -v` is no help: some shells make it absolute.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::messages`](../messages.md) · approximate · 1 relation of a part inside · [`src/messages/hook_line.rs:10`](../../../../../src/messages/hook_line.rs#L10)
- [module `ikarita::setup::driver`](driver.md) · approximate · `use` line · [`src/setup/driver.rs:21`](../../../../../src/setup/driver.rs#L21)
- [module `ikarita::setup::manager`](manager.md) · approximate · `use` line · [`src/setup/manager.rs:13`](../../../../../src/setup/manager.rs#L13)
- [module `ikarita::setup::script`](script.md) · approximate · `use` line · [`src/setup/script.rs:9`](../../../../../src/setup/script.rs#L9)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__setup__driver["module driver"]
  crate__ikarita__setup__manager["module manager"]
  crate__ikarita__setup__script["module script"]
  crate__ikarita__setup__search_Upath["module search_path"]:::this
  crate__ikarita__messages -.-> crate__ikarita__setup__search_Upath
  crate__ikarita__setup__driver -.-> crate__ikarita__setup__search_Upath
  crate__ikarita__setup__manager -.-> crate__ikarita__setup__search_Upath
  crate__ikarita__setup__script -.-> crate__ikarita__setup__search_Upath
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
