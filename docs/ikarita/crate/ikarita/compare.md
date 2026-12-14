---
type: Part
title: "module ikarita::compare"
description: "The map files against the folder (09a, \"The safety rule\"; 10b): the action of each file for `map`, with the checks 1 and 2 of the safety rule, and the group of each file for `check`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::compare`

# module `ikarita::compare`

- Kind: module
- Code: [`src/compare.rs`](../../../../src/compare.rs)

## What it does

> The map files against the folder (09a, "The safety rule"; 10b): the
> action of each file for `map`, with the checks 1 and 2 of the safety
> rule, and the group of each file for `check`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/compare.rs:9`](../../../../src/compare.rs#L9)
- [module `ikarita::folder`](folder.md) · approximate · `use` line, path in the code · [`src/compare.rs:11`](../../../../src/compare.rs#L11)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, path in the code · [`src/compare.rs:12`](../../../../src/compare.rs#L12)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/check.rs:12`](../../../../src/commands/check.rs#L12)
- [module `ikarita::hook`](hook.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/hook.rs:13`](../../../../src/hook.rs#L13)
- [module `ikarita::write`](write.md) · approximate · `use` line · [`src/write.rs:16`](../../../../src/write.rs#L16)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__compare["module compare"]:::this
  crate__ikarita__folder["module folder"]
  crate__ikarita__hook["module hook"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__write["module write"]
  crate__ikarita__commands -.-> crate__ikarita__compare
  crate__ikarita__compare -.-> crate__ikarita_core
  crate__ikarita__compare -.-> crate__ikarita__folder
  crate__ikarita__compare -.-> crate__ikarita__messages
  crate__ikarita__hook -.-> crate__ikarita__compare
  crate__ikarita__write -.-> crate__ikarita__compare
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
