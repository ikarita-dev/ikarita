---
type: Part
title: "module ikarita-reader-go::patterns::cobra::resolve"
description: "The resolution of the pattern `cobra-command` (05c, \"cobra commands\", steps 3 and 4): the command that each expression names, and the steps of the tree from the calls `AddCommand`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::patterns`](../../patterns.md) › [module `ikarita-reader-go::patterns::cobra`](../cobra.md) › module `ikarita-reader-go::patterns::cobra::resolve`

# module `ikarita-reader-go::patterns::cobra::resolve`

- Kind: module
- Code: [`crates/reader-go/src/patterns/cobra/resolve.rs`](../../../../../../crates/reader-go/src/patterns/cobra/resolve.rs)

## What it does

> The resolution of the pattern `cobra-command` (05c, "cobra commands",
> steps 3 and 4): the command that each expression names, and the steps
> of the tree from the calls `AddCommand`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::patterns::cobra::collect`](collect.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/cobra/resolve.rs:5`](../../../../../../crates/reader-go/src/patterns/cobra/resolve.rs#L5)

Indirect: 2 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__patterns__cobra__collect["module collect"]
  crate__ikarita_reader_go__patterns__cobra__resolve["module resolve"]:::this
  crate__ikarita_reader_go__patterns__cobra__resolve -.-> crate__ikarita_reader_go__patterns__cobra__collect
  classDef this stroke-width:3px
```
