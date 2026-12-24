---
type: Part
title: "module ikarita-core::change"
description: "The change between the compared map and now (07c, D44, D50, D51, D53, D99): the change of each part, of its entry points and pages, the marks and lines of each level, and the counts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::change`

# module `ikarita-core::change`

- Kind: module
- Code: [`crates/core/src/change.rs`](../../../../crates/core/src/change.rs)

## What it does

> The change between the compared map and now (07c, D44, D50, D51, D53,
> D99): the change of each part, of its entry points and pages, the
> marks and lines of each level, and the counts. The tool calculates all
> of it; the page only shows it (D91).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/core/src/change.rs:12`](../../../../crates/core/src/change.rs#L12)
- [module `ikarita-core::build`](build.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/change.rs:14`](../../../../crates/core/src/change.rs#L14)
- [module `ikarita-core::content`](content.md) · approximate · 1 relation of a part inside · [`crates/core/src/change/parts.rs:11`](../../../../crates/core/src/change/parts.rs#L11)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/change.rs:15`](../../../../crates/core/src/change.rs#L15)
- [module `ikarita-core::request`](request.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/change.rs:16`](../../../../crates/core/src/change.rs#L16)

Indirect: 24 more parts, through the parts above.

## Used by

- [module `ikarita-core::request`](request.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/changed.rs:7`](../../../../crates/core/src/request/changed.rs#L7)

Indirect: 22 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__change["module change"]:::this
  crate__ikarita_core__content["module content"]
  crate__ikarita_core__levels["module levels"]
  crate__ikarita_core__request["module request"]
  crate__ikarita_core__change -.-> crate__ikarita_model
  crate__ikarita_core__change -.-> crate__ikarita_core__build
  crate__ikarita_core__change -.-> crate__ikarita_core__content
  crate__ikarita_core__change -.-> crate__ikarita_core__levels
  crate__ikarita_core__change -.-> crate__ikarita_core__request
  crate__ikarita_core__request -.-> crate__ikarita_core__change
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 5 related parts outside and 9 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]:::outside
  crate__ikarita_core__content["module content"]:::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  subgraph crate__ikarita_core__change ["module change"]
    crate__ikarita_core__change__folders["module folders"]
    crate__ikarita_core__change__level["module level"]
    crate__ikarita_core__change__parts["module parts"]
  end
  crate__ikarita_core__change__folders -.-> crate__ikarita_model
  crate__ikarita_core__change__folders -.-> crate__ikarita_core__levels
  crate__ikarita_core__change__level -.-> crate__ikarita_model
  crate__ikarita_core__change__level -.-> crate__ikarita_core__levels
  crate__ikarita_core__change__level -.-> crate__ikarita_core__request
  crate__ikarita_core__change__parts -.-> crate__ikarita_model
  crate__ikarita_core__change__parts -.-> crate__ikarita_core__build
  crate__ikarita_core__change__parts -.-> crate__ikarita_core__content
  crate__ikarita_core__change__parts -.-> crate__ikarita_core__levels
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::change::folders`](change/folders.md) · The marks of the folders (20a, "The change view", D254): a folder is `new` when each part of level 1 that it holds is new, else `changed` when one part that it holds has a mark; never removed. · uses 2, used by 0
- [module `ikarita-core::change::level`](change/level.md) · The marks of the boxes and the lines of one level, "may be affected" and the counts (07c, D50, D51, D99). · uses 3, used by 0
- [module `ikarita-core::change::parts`](change/parts.md) · The change of each part (07c, "The change of a part", "The change of an entry point and of a page", "Description not updated"; D34, D44, D53, D139). · uses 4, used by 0
