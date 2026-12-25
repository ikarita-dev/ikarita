---
type: Part
title: "module ikarita-core::levels"
description: "The levels of the map (07b, D31, D41, D50): the parts of each level, its boxes and lines, the picture that the places need (08a), its counts, and where the page starts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::levels`

# module `ikarita-core::levels`

- Kind: module
- Code: [`crates/core/src/levels.rs`](../../../../crates/core/src/levels.rs)

## What it does

> The levels of the map (07b, D31, D41, D50): the parts of each level,
> its boxes and lines, the picture that the places need (08a), its
> counts, and where the page starts.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/core/src/levels.rs:13`](../../../../crates/core/src/levels.rs#L13)
- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/levels.rs:15`](../../../../crates/core/src/levels.rs#L15)
- [module `ikarita-core::flow`](flow.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/levels.rs:16`](../../../../crates/core/src/levels.rs#L16)
- [module `ikarita-core::request`](request.md) · approximate · `use` line, path in the code · [`crates/core/src/levels.rs:17`](../../../../crates/core/src/levels.rs#L17)
- [module `ikarita-core::tree`](tree.md) · approximate · `use` line · [`crates/core/src/levels.rs:18`](../../../../crates/core/src/levels.rs#L18)

Indirect: 25 more parts, through the parts above.

## Used by

- [module `ikarita-core::change`](change.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/change.rs:16`](../../../../crates/core/src/change.rs#L16)
- [module `ikarita-core::flow`](flow.md) · approximate · 5 relations of parts inside · [`crates/core/src/flow/around.rs:10`](../../../../crates/core/src/flow/around.rs#L10)
- [module `ikarita-core::impact`](impact.md) · approximate · `use` line · [`crates/core/src/impact.rs:11`](../../../../crates/core/src/impact.rs#L11)
- [module `ikarita-core::neighbours`](neighbours.md) · approximate · `use` line · [`crates/core/src/neighbours.rs:10`](../../../../crates/core/src/neighbours.rs#L10)
- [module `ikarita-core::pages`](pages.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/pages.rs:23`](../../../../crates/core/src/pages.rs#L23)
- [module `ikarita-core::places`](places.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/core/src/places.rs:30`](../../../../crates/core/src/places.rs#L30)
- [module `ikarita-core::request`](request.md) · approximate · 9 relations of parts inside · [`crates/core/src/request/data.rs:13`](../../../../crates/core/src/request/data.rs#L13)
- [module `ikarita-core::run`](run.md) · approximate · path in the code · [`crates/core/src/run.rs:92`](../../../../crates/core/src/run.rs#L92)

Indirect: 16 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 5 parts inside, 3 related parts outside and 13 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__change["module change"]:::outside
  crate__ikarita_core__flow["module flow"]:::outside
  subgraph crate__ikarita_core__levels ["module levels"]
    crate__ikarita_core__levels__folders["module folders"]
    crate__ikarita_core__levels___T69ndex["module index"]
    crate__ikarita_core__levels__lines["module lines"]
    crate__ikarita_core__levels__one_Umap["module one_map"]
    crate__ikarita_core__levels__texts["module texts"]
  end
  crate__ikarita_core__change -.-> crate__ikarita_core__levels__folders
  crate__ikarita_core__levels__folders -.-> crate__ikarita_model
  crate__ikarita_core__levels___T69ndex -.-> crate__ikarita_model
  crate__ikarita_core__levels___T69ndex -.-> crate__ikarita_core__levels__folders
  crate__ikarita_core__levels__lines -.-> crate__ikarita_model
  crate__ikarita_core__levels__lines -.-> crate__ikarita_core__levels___T69ndex
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_model
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__flow
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__levels__folders
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__levels___T69ndex
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__levels__lines
  crate__ikarita_core__levels__texts -.-> crate__ikarita_model
  crate__ikarita_core__levels__texts -.-> crate__ikarita_core__levels__folders
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::levels::one_map`](levels/one_map.md) · The levels of one map, and one level of now with the compared map (07b, "With a compared map"). · uses 5, used by 0
- [module `ikarita-core::levels::texts`](levels/texts.md) · The texts of the path row and of the head of a picture (20b, "The path row", "The frame and its head"). · uses 2, used by 0

### Row 2

- [module `ikarita-core::levels::lines`](levels/lines.md) · The lines of each level of one map (07b, "How a relation shows on a level", D50), and the boxes that they need. · uses 2, used by 1

### Row 3

- [module `ikarita-core::levels::folders`](levels/folders.md) · The folders of the map (20a, "Which folders become a box", D250, D251): the folders of the repository that hold two or more Apps or folder boxes, their holders, their items and their names `dir:<path>`. · uses 1, used by 4
- [module `ikarita-core::levels::index`](levels/~69ndex.md) · The tree of the parts of one map, by number: the parent, the children and the chain of each part. · uses 2, used by 2
