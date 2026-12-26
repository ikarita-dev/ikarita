---
type: Part
title: "module ikarita::version::stamp"
description: "The version that a run writes into the map (11c, \"The builds\", D161): a release build writes its own version and raises an older map; a build from source never raises a map, and marks a new map with the build identifier `source`, which a release build later takes away."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::version`](../version.md) › module `ikarita::version::stamp`

# module `ikarita::version::stamp`

- Kind: module
- Code: [`src/version/stamp.rs`](../../../../../src/version/stamp.rs)

## What it does

> The version that a run writes into the map (11c, "The builds", D161):
> a release build writes its own version and raises an older map; a
> build from source never raises a map, and marks a new map with the
> build identifier `source`, which a release build later takes away.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands.rs:33`](../../../../../src/commands.rs#L33)
- [module `ikarita::description_file`](../description_file.md) · approximate · 1 relation of a part inside · [`src/description_file/keep.rs:20`](../../../../../src/description_file/keep.rs#L20)
- [module `ikarita::hook`](../hook.md) · approximate · 1 relation of a part inside · [`src/hook/events.rs:28`](../../../../../src/hook/events.rs#L28)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/messages.rs:12`](../../../../../src/messages.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__description_Ufile["module description_file"]:::outside
  crate__ikarita__hook["module hook"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__version__stamp["module stamp"]:::this
  crate__ikarita__commands -.-> crate__ikarita__version__stamp
  crate__ikarita__description_Ufile -.-> crate__ikarita__version__stamp
  crate__ikarita__hook -.-> crate__ikarita__version__stamp
  crate__ikarita__messages -.-> crate__ikarita__version__stamp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
