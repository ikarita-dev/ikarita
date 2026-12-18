---
type: Part
title: "module ikarita::skill::mark"
description: "The mark of the tool in a `SKILL.md` (15, \"The header\"): the key `<name>-version` inside `metadata`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::skill`](../skill.md) › module `ikarita::skill::mark`

# module `ikarita::skill::mark`

- Kind: module
- Code: [`src/skill/mark.rs`](../../../../../src/skill/mark.rs)

## What it does

> The mark of the tool in a `SKILL.md` (15, "The header"): the key
> `<name>-version` inside `metadata`. A `SKILL.md` that has it, with the
> `name` of the tool, was written by the tool. The file can be hostile,
> so the read and the parse have limits.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../../ikarita-exec.md) · approximate · path in the code · [`src/skill/mark.rs:39`](../../../../../src/skill/mark.rs#L39)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/skill/mark.rs:9`](../../../../../src/skill/mark.rs#L9)

## Used by

- [module `ikarita::skill::at_map`](at_map.md) · approximate · `use` line, path in the code · [`src/skill/at_map.rs:15`](../../../../../src/skill/at_map.rs#L15)
- [module `ikarita::skill::install`](install.md) · approximate · `use` line, path in the code · [`src/skill/install.rs:11`](../../../../../src/skill/install.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__skill__at_Umap["module at_map"]
  crate__ikarita__skill__install["module install"]
  crate__ikarita__skill__mark["module mark"]:::this
  crate__ikarita__skill__at_Umap -.-> crate__ikarita__skill__mark
  crate__ikarita__skill__install -.-> crate__ikarita__skill__mark
  crate__ikarita__skill__mark -.-> crate__ikarita_exec
  crate__ikarita__skill__mark -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
