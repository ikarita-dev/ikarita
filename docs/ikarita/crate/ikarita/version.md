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

- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands.rs:25`](../../../../src/commands.rs#L25)
- [module `ikarita::hook`](hook.md) · approximate · 1 relation of a part inside · [`src/hook/events.rs:25`](../../../../src/hook/events.rs#L25)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, path in the code · [`src/messages.rs:12`](../../../../src/messages.rs#L12)

Indirect: 10 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__hook["module hook"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__version["module version"]:::this
  crate__ikarita__commands -.-> crate__ikarita__version
  crate__ikarita__hook -.-> crate__ikarita__version
  crate__ikarita__messages -.-> crate__ikarita__version
  crate__ikarita__version -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
