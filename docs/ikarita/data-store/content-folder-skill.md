---
type: Part
title: "content folder skill"
description: "Content folder: files `1 .md`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `skill`

# content folder `skill`

- Kind: content folder
- Code: [`skill/`](../../../skill/)

## Used for

`ikarita ›`

- [module `ikarita::skill`](../crate/ikarita/skill.md): The skill (15): the text that tells an agent how to use the tool. Reads `skill`.

## What it does

- Files: `1 .md`

## Uses

None.

## Used by

- [crate `ikarita`](../crate/ikarita.md) · approximate · reads `skill`, 1 relation of a part inside · [`src/skill.rs:19`](../../../src/skill.rs#L19)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_skill[("content folder skill")]:::this
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita -.-> data_store__content_folder_skill
  classDef this stroke-width:3px
```
