---
type: Part
title: "module ikarita-core::pages::mermaid"
description: "The Mermaid pictures of the committed map (09b, \"The pictures\"): the identifier and the box of a part, the line of a relation, the order of the lines of a picture, and the limit of a picture (D114, D123)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::mermaid`

# module `ikarita-core::pages::mermaid`

- Kind: module
- Code: [`crates/core/src/pages/mermaid.rs`](../../../../../crates/core/src/pages/mermaid.rs)

## What it does

> The Mermaid pictures of the committed map (09b, "The pictures"): the
> identifier and the box of a part, the line of a relation, the order of
> the lines of a picture, and the limit of a picture (D114, D123).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/pages/mermaid.rs:7`](../../../../../crates/core/src/pages/mermaid.rs#L7)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/pages/mermaid.rs:10`](../../../../../crates/core/src/pages/mermaid.rs#L10)
- [module `ikarita-core::pages::words`](words.md) · approximate · `use` line · [`crates/core/src/pages/mermaid.rs:9`](../../../../../crates/core/src/pages/mermaid.rs#L9)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-core::pages::levels`](levels.md) · approximate · `use` line, path in the code · [`crates/core/src/pages/levels.rs:10`](../../../../../crates/core/src/pages/levels.rs#L10)
- [module `ikarita-core::pages::relations`](relations.md) · approximate · `use` line, path in the code · [`crates/core/src/pages/relations.rs:7`](../../../../../crates/core/src/pages/relations.rs#L7)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__pages__levels["module levels"]
  crate__ikarita_core__pages__mermaid["module mermaid"]:::this
  crate__ikarita_core__pages__relations["module relations"]
  crate__ikarita_core__pages__words["module words"]
  crate__ikarita_core__pages__levels -.-> crate__ikarita_core__pages__mermaid
  crate__ikarita_core__pages__mermaid -.-> crate__ikarita_model
  crate__ikarita_core__pages__mermaid -.-> crate__ikarita_core__levels
  crate__ikarita_core__pages__mermaid -.-> crate__ikarita_core__pages__words
  crate__ikarita_core__pages__relations -.-> crate__ikarita_core__pages__mermaid
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
