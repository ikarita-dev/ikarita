---
type: Part
title: "module ikarita::version"
description: "The versions of a map (11c, \"The versions\"): `x-<name>-version` of the README, compared with the version of the tool by the rules of SemVer 2.0 (D157)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::version`

# module `ikarita::version`

- Kind: module
- Code: [`src/version.rs`](../../../../src/version.rs)

## What it does

> The versions of a map (11c, "The versions"): `x-<name>-version` of the
> README, compared with the version of the tool by the rules of SemVer
> 2.0 (D157).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/version.rs:7`](../../../../src/version.rs#L7)

## Used by

- [module `ikarita::agents`](agents.md) · approximate · 1 relation of a part inside · [`src/agents/block.rs:12`](../../../../src/agents/block.rs#L12)
- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 4 relations of parts inside · [`src/commands.rs:32`](../../../../src/commands.rs#L32)
- [module `ikarita::hook`](hook.md) · approximate · 2 relations of parts inside · [`src/hook/events.rs:27`](../../../../src/hook/events.rs#L27)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/messages.rs:13`](../../../../src/messages.rs#L13)
- [module `ikarita::skill`](skill.md) · approximate · 1 relation of a part inside · [`src/skill/at_map.rs:18`](../../../../src/skill/at_map.rs#L18)

Indirect: 12 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__agents["module agents"]
  crate__ikarita__commands["module commands"]
  crate__ikarita__hook["module hook"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__skill["module skill"]
  crate__ikarita__version["module version"]:::this
  crate__ikarita__agents -.-> crate__ikarita__version
  crate__ikarita__commands -.-> crate__ikarita__version
  crate__ikarita__hook -.-> crate__ikarita__version
  crate__ikarita__messages -.-> crate__ikarita__version
  crate__ikarita__skill -.-> crate__ikarita__version
  crate__ikarita__version -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__hook["module hook"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  subgraph crate__ikarita__version ["module version"]
    crate__ikarita__version__stamp["module stamp"]
  end
  crate__ikarita__commands -.-> crate__ikarita__version__stamp
  crate__ikarita__hook -.-> crate__ikarita__version__stamp
  crate__ikarita__messages -.-> crate__ikarita__version__stamp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::version::stamp`](version/stamp.md) · The version that a run writes into the map (11c, "The builds", D161): a release build writes its own version and raises an older map; a build from source never raises a map, and marks a new map with the build identifier `source`, which a release build later takes away. · uses 0, used by 3
