---
type: Part
title: "module ikarita::folder"
description: "The files of the map folder `docs/<name>/` (09a, which files are files of the tool): each file of the tree in the folder is a file of the tool, a foreign file, or a temporary file that a run left."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::folder`

# module `ikarita::folder`

- Kind: module
- Code: [`src/folder.rs`](../../../../src/folder.rs)

## What it does

> The files of the map folder `docs/<name>/` (09a, which files are files
> of the tool): each file of the tree in the folder is a file of
> the tool, a foreign file, or a temporary file that a run left.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/folder.rs:9`](../../../../src/folder.rs#L9)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/folder.rs:10`](../../../../src/folder.rs#L10)

## Used by

- [module `ikarita::commands`](commands.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands.rs:20`](../../../../src/commands.rs#L20)
- [module `ikarita::compare`](compare.md) · approximate · `use` line, path in the code · [`src/compare.rs:11`](../../../../src/compare.rs#L11)
- [module `ikarita::hook`](hook.md) · approximate · 1 relation of a part inside · [`src/hook/folder.rs:13`](../../../../src/hook/folder.rs#L13)
- [module `ikarita::setup`](setup.md) · approximate · `use` line · [`src/setup.rs:25`](../../../../src/setup.rs#L25)
- [module `ikarita::write`](write.md) · approximate · `use` line · [`src/write.rs:18`](../../../../src/write.rs#L18)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__compare["module compare"]
  crate__ikarita__folder["module folder"]:::this
  crate__ikarita__hook["module hook"]
  crate__ikarita__setup["module setup"]
  crate__ikarita__write["module write"]
  crate__ikarita__commands -.-> crate__ikarita__folder
  crate__ikarita__compare -.-> crate__ikarita__folder
  crate__ikarita__folder -.-> crate__ikarita_core
  crate__ikarita__folder -.-> crate__ikarita_model
  crate__ikarita__hook -.-> crate__ikarita__folder
  crate__ikarita__setup -.-> crate__ikarita__folder
  crate__ikarita__write -.-> crate__ikarita__folder
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
