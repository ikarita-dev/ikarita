---
type: Part
title: "module ikarita::tree_json"
description: "Gives the list \"Parts\" the paths and changes of git, and writes its rows into the snapshot of the page."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::tree_json`

# module `ikarita::tree_json`

- Kind: module
- Code: [`src/tree_json.rs`](../../../../src/tree_json.rs)

## What it does

The description file:

> Gives the list "Parts" the paths and changes of git, and writes its rows into the snapshot of the page.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4871be2. The code changed after this text.

The doc comment:

> The list "Parts" in a snapshot (14a, "The list Parts"; 33a): the entries
> of the list from what git gives, and the JSON form of its rows.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, path in the code · [`src/tree_json.rs:8`](../../../../src/tree_json.rs#L8)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line · [`src/tree_json.rs:9`](../../../../src/tree_json.rs#L9)
- [module `ikarita::leaving`](leaving.md) · approximate · `use` line · [`src/tree_json.rs:13`](../../../../src/tree_json.rs#L13)

Indirect: 41 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 1 relation of a part inside · [`src/commands/now.rs:22`](../../../../src/commands/now.rs#L22)
- [module `ikarita::snapshot`](snapshot.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:23`](../../../../src/snapshot.rs#L23)

Indirect: 16 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__leaving["module leaving"]
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__tree_Ujson["module tree_json"]:::this
  crate__ikarita__commands -.-> crate__ikarita__tree_Ujson
  crate__ikarita__snapshot -.-> crate__ikarita__tree_Ujson
  crate__ikarita__tree_Ujson -.-> crate__ikarita_core
  crate__ikarita__tree_Ujson -.-> crate__ikarita_git
  crate__ikarita__tree_Ujson -.-> crate__ikarita__leaving
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
