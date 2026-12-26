---
type: Part
title: "module ikarita::description_file::moves"
description: "The move of an entry with its part (29a, \"Moves and removals\"; D522, D549): when git renames the file of a part, or an App gets a new name in its manifest, the entry goes to the new stable name; the entry of a part that the change removes goes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::description_file`](../description_file.md) › module `ikarita::description_file::moves`

# module `ikarita::description_file::moves`

- Kind: module
- Code: [`src/description_file/moves.rs`](../../../../../src/description_file/moves.rs)

## What it does

> The move of an entry with its part (29a, "Moves and removals"; D522, D549): when git renames the file of a part, or an App gets a new name in its manifest, the entry goes to the new stable name; the entry of a part that the change removes goes. A text of a part that `HEAD` never had stays. While a file that says which parts there are cannot be read, no entry goes (D985).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/description_file/moves.rs:5`](../../../../../src/description_file/moves.rs#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__description_Ufile__moves["module moves"]:::this
  crate__ikarita__description_Ufile__moves -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
