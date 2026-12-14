---
type: Part
title: "module ikarita-reader-go::patterns::cobra::collect"
description: "What the pattern `cobra-command` reads in a Go package (05c, \"cobra commands\", steps 1 to 4): the command literals, where each is bound, the constructors, and the calls `AddCommand`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::patterns`](../../patterns.md) › [module `ikarita-reader-go::patterns::cobra`](../cobra.md) › module `ikarita-reader-go::patterns::cobra::collect`

# module `ikarita-reader-go::patterns::cobra::collect`

- Kind: module
- Code: [`crates/reader-go/src/patterns/cobra/collect.rs`](../../../../../../crates/reader-go/src/patterns/cobra/collect.rs)

## What it does

> What the pattern `cobra-command` reads in a Go package (05c, "cobra
> commands", steps 1 to 4): the command literals, where each is bound,
> the constructors, and the calls `AddCommand`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-go/src/patterns/cobra/collect.rs:10`](../../../../../../crates/reader-go/src/patterns/cobra/collect.rs#L10)
- [module `ikarita-reader-go::patterns::cobra::literal`](literal.md) · approximate · `use` line · [`crates/reader-go/src/patterns/cobra/collect.rs:9`](../../../../../../crates/reader-go/src/patterns/cobra/collect.rs#L9)
- [module `ikarita-reader-go::patterns::node`](../node.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/cobra/collect.rs:12`](../../../../../../crates/reader-go/src/patterns/cobra/collect.rs#L12)

## Used by

- [module `ikarita-reader-go::patterns::cobra::resolve`](resolve.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/cobra/resolve.rs:5`](../../../../../../crates/reader-go/src/patterns/cobra/resolve.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__parse["module parse"]:::outside
  crate__ikarita_reader_go__patterns__cobra__collect["module collect"]:::this
  crate__ikarita_reader_go__patterns__cobra__literal["module literal"]
  crate__ikarita_reader_go__patterns__cobra__resolve["module resolve"]
  crate__ikarita_reader_go__patterns__node["module node"]:::outside
  crate__ikarita_reader_go__patterns__cobra__collect -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns__cobra__collect -.-> crate__ikarita_reader_go__patterns__cobra__literal
  crate__ikarita_reader_go__patterns__cobra__collect -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__cobra__resolve -.-> crate__ikarita_reader_go__patterns__cobra__collect
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
