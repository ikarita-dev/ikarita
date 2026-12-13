---
type: Part
title: "module ikarita-reader-go::patterns::cobra::literal"
description: "The command literals of the pattern `cobra-command` (05c, \"cobra commands\", steps 1 and 2): a composite literal of the type `cobra.Command`, its name and its `Run`, and a constructor."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::patterns`](../../patterns.md) › [module `ikarita-reader-go::patterns::cobra`](../cobra.md) › module `ikarita-reader-go::patterns::cobra::literal`

# module `ikarita-reader-go::patterns::cobra::literal`

- Kind: module
- Code: [`crates/reader-go/src/patterns/cobra/literal.rs`](../../../../../../crates/reader-go/src/patterns/cobra/literal.rs)

## What it does

> The command literals of the pattern `cobra-command` (05c, "cobra
> commands", steps 1 and 2): a composite literal of the type
> `cobra.Command`, its name and its `Run`, and a constructor.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::patterns::node`](../node.md) · approximate · `use` line · [`crates/reader-go/src/patterns/cobra/literal.rs:8`](../../../../../../crates/reader-go/src/patterns/cobra/literal.rs#L8)

## Used by

- [module `ikarita-reader-go::patterns::cobra::collect`](collect.md) · approximate · `use` line · [`crates/reader-go/src/patterns/cobra/collect.rs:9`](../../../../../../crates/reader-go/src/patterns/cobra/collect.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__patterns__cobra__collect["module collect"]
  crate__ikarita_reader_go__patterns__cobra__literal["module literal"]:::this
  crate__ikarita_reader_go__patterns__node["module node"]:::outside
  crate__ikarita_reader_go__patterns__cobra__collect -.-> crate__ikarita_reader_go__patterns__cobra__literal
  crate__ikarita_reader_go__patterns__cobra__literal -.-> crate__ikarita_reader_go__patterns__node
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
