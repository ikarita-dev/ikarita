---
type: Part
title: "module ikarita::skill::install"
description: "The installation of the skill in one target (15, \"The steps for each target\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::skill`](../skill.md) › module `ikarita::skill::install`

# module `ikarita::skill::install`

- Kind: module
- Code: [`src/skill/install.rs`](../../../../../src/skill/install.rs)

## What it does

> The installation of the skill in one target (15, "The steps for each
> target"). The tool never overwrites a `SKILL.md` that it did not
> write, never writes through a symbolic link at `SKILL.md`, and never
> changes or deletes another file of the folder.

## Entry points and pages

None.

## Uses

- [module `ikarita::skill::mark`](mark.md) · approximate · `use` line, path in the code · [`src/skill/install.rs:11`](../../../../../src/skill/install.rs#L11)
- [module `ikarita::write`](../write.md) · approximate · `use` line, path in the code · [`src/skill/install.rs:12`](../../../../../src/skill/install.rs#L12)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/skill.rs:16`](../../../../../src/commands/skill.rs#L16)
- [module `ikarita::skill::at_map`](at_map.md) · approximate · `use` line, path in the code · [`src/skill/at_map.rs:14`](../../../../../src/skill/at_map.rs#L14)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__skill__at_Umap["module at_map"]
  crate__ikarita__skill__install["module install"]:::this
  crate__ikarita__skill__mark["module mark"]
  crate__ikarita__write["module write"]:::outside
  crate__ikarita__commands -.-> crate__ikarita__skill__install
  crate__ikarita__skill__at_Umap -.-> crate__ikarita__skill__install
  crate__ikarita__skill__install -.-> crate__ikarita__skill__mark
  crate__ikarita__skill__install -.-> crate__ikarita__write
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
