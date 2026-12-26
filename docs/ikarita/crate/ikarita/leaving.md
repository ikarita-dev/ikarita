---
type: Part
title: "module ikarita::leaving"
description: "Decides which new files a page or a share that leaves the computer must not name: each file in no commit, except the one that a part of code comes from and the file by which a reader finds an App."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::leaving`

# module `ikarita::leaving`

- Kind: module
- Code: [`src/leaving.rs`](../../../../src/leaving.rs)

## What it does

The description file:

> Decides which new files a page or a share that leaves the computer must not name: each file in no commit, except the one that a part of code comes from and the file by which a reader finds an App. The map that leaves is made from the tree without them.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4871be2.

The doc comment:

> What a page or a share that leaves the computer can name (D757, D780):
> the files that are in no commit, without the ones that a part of code
> comes from. The map that leaves is made from the tree without them, so
> no path, no count and no line can come from such a file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/leaving.rs:8`](../../../../src/leaving.rs#L8)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line · [`src/leaving.rs:9`](../../../../src/leaving.rs#L9)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`src/leaving.rs:11`](../../../../src/leaving.rs#L11)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/leaving.rs:14`](../../../../src/leaving.rs#L14)

Indirect: 43 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/now.rs:18`](../../../../src/commands/now.rs#L18)
- [module `ikarita::tree_json`](tree_json.md) · approximate · `use` line · [`src/tree_json.rs:13`](../../../../src/tree_json.rs#L13)

Indirect: 16 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__history["module history"]
  crate__ikarita__leaving["module leaving"]:::this
  crate__ikarita__tree_Ujson["module tree_json"]
  crate__ikarita__commands -.-> crate__ikarita__leaving
  crate__ikarita__leaving -.-> crate__ikarita_core
  crate__ikarita__leaving -.-> crate__ikarita_git
  crate__ikarita__leaving -.-> crate__ikarita_model
  crate__ikarita__leaving -.-> crate__ikarita__history
  crate__ikarita__tree_Ujson -.-> crate__ikarita__leaving
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
