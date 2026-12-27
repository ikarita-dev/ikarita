---
type: Part
title: "module ikarita::merge_driver"
description: "`<name> merge-driver <base> <current> <other> <path>` (11d): the merge driver of the map folder, which git runs for each file of `docs/<name>/` that both branches changed."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::merge_driver`

# module `ikarita::merge_driver`

- Kind: module
- Code: [`src/merge_driver.rs`](../../../../src/merge_driver.rs)

## What it does

> `<name> merge-driver <base> <current> <other> <path>` (11d): the merge
> driver of the map folder, which git runs for each file of
> `docs/<name>/` that both branches changed. Only for the merge setting
> of the tool; not in the help. A map file in the folder keeps the page
> of the current branch, because the hook makes the whole map again (D72).
> Each other file gets the normal text merge of git, so a change to a foreign file
> is never lost (audit of M2, finding 5). It touches no hook, no setting
> and no other file, and prints nothing.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line · [`src/merge_driver.rs:13`](../../../../src/merge_driver.rs#L13)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line, path in the code · [`src/merge_driver.rs:14`](../../../../src/merge_driver.rs#L14)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/merge_driver.rs:15`](../../../../src/merge_driver.rs#L15)
- [module `ikarita::folder`](folder.md) · approximate · `use` line · [`src/merge_driver.rs:17`](../../../../src/merge_driver.rs#L17)

Indirect: 45 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](cli.md) · approximate · `use` line · [`src/cli.rs:23`](../../../../src/cli.rs#L23)

Indirect: 23 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__cli["module cli"]
  crate__ikarita__folder["module folder"]
  crate__ikarita__merge_Udriver["module merge_driver"]:::this
  crate__ikarita__cli -.-> crate__ikarita__merge_Udriver
  crate__ikarita__merge_Udriver -.-> crate__ikarita_exec
  crate__ikarita__merge_Udriver -.-> crate__ikarita_git
  crate__ikarita__merge_Udriver -.-> crate__ikarita_model
  crate__ikarita__merge_Udriver -.-> crate__ikarita__folder
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
