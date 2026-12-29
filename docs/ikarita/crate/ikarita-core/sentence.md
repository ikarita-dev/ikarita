---
type: Part
title: "module ikarita-core::sentence"
description: "The first sentence of the text of a doc comment (02b, \"The first sentence\")."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::sentence`

# module `ikarita-core::sentence`

- Kind: module
- Code: [`crates/core/src/sentence.rs`](../../../../crates/core/src/sentence.rs)

## What it does

> The first sentence of the text of a doc comment (02b, "The first
> sentence"). The text is already uniform (see `describe`).

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:28`](../../../../crates/core/src/build.rs#L28)
- [module `ikarita-core::describe`](describe.md) · approximate · `use` line · [`crates/core/src/describe.rs:7`](../../../../crates/core/src/describe.rs#L7)
- [module `ikarita-core::entries`](entries.md) · approximate · `use` line · [`crates/core/src/entries.rs:17`](../../../../crates/core/src/entries.rs#L17)

Indirect: 28 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__describe["module describe"]
  crate__ikarita_core__entries["module entries"]
  crate__ikarita_core__sentence["module sentence"]:::this
  crate__ikarita_core__build -.-> crate__ikarita_core__sentence
  crate__ikarita_core__describe -.-> crate__ikarita_core__sentence
  crate__ikarita_core__entries -.-> crate__ikarita_core__sentence
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_core__sentence ["module sentence"]
    crate__ikarita_core__sentence__links["module links"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::sentence::links`](sentence/links.md) · Step 5 of the first sentence (02b): the targets of links are removed. · uses 0, used by 0
