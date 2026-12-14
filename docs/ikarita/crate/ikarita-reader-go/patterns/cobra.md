---
type: Part
title: "module ikarita-reader-go::patterns::cobra"
description: "The pattern `cobra-command` (05c, \"cobra commands\", steps 5 to 7): the roots of the tree of commands, and a walk from each root, with a stack of its own."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::patterns`](../patterns.md) › module `ikarita-reader-go::patterns::cobra`

# module `ikarita-reader-go::patterns::cobra`

- Kind: module
- Code: [`crates/reader-go/src/patterns/cobra.rs`](../../../../../crates/reader-go/src/patterns/cobra.rs)

## What it does

> The pattern `cobra-command` (05c, "cobra commands", steps 5 to 7): the
> roots of the tree of commands, and a walk from each root, with a stack
> of its own.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/cobra.rs:11`](../../../../../crates/reader-go/src/patterns/cobra.rs#L11)
- [module `ikarita-reader-go::parse`](../parse.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/patterns/cobra.rs:16`](../../../../../crates/reader-go/src/patterns/cobra.rs#L16)
- [module `ikarita-reader-go::patterns::node`](node.md) · approximate · 2 relations of parts inside · [`crates/reader-go/src/patterns/cobra/collect.rs:12`](../../../../../crates/reader-go/src/patterns/cobra/collect.rs#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](../entries.md) · approximate · path in the code · [`crates/reader-go/src/entries.rs:148`](../../../../../crates/reader-go/src/entries.rs#L148)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]:::outside
  crate__ikarita_reader_go__parse["module parse"]:::outside
  crate__ikarita_reader_go__patterns__cobra["module cobra"]:::this
  crate__ikarita_reader_go__patterns__node["module node"]
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__patterns__cobra
  crate__ikarita_reader_go__patterns__cobra -.-> crate__ikarita_model
  crate__ikarita_reader_go__patterns__cobra -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns__cobra -.-> crate__ikarita_reader_go__patterns__node
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 3 parts inside, 2 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_go__parse["module parse"]:::outside
  crate__ikarita_reader_go__patterns__node["module node"]:::outside
  subgraph crate__ikarita_reader_go__patterns__cobra ["module cobra"]
    crate__ikarita_reader_go__patterns__cobra__collect["module collect"]
    crate__ikarita_reader_go__patterns__cobra__literal["module literal"]
    crate__ikarita_reader_go__patterns__cobra__resolve["module resolve"]
  end
  crate__ikarita_reader_go__patterns__cobra__collect -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns__cobra__collect -.-> crate__ikarita_reader_go__patterns__cobra__literal
  crate__ikarita_reader_go__patterns__cobra__collect -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__cobra__literal -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__cobra__resolve -.-> crate__ikarita_reader_go__patterns__cobra__collect
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::patterns::cobra::resolve`](cobra/resolve.md) · The resolution of the pattern `cobra-command` (05c, "cobra commands", steps 3 and 4): the command that each expression names, and the steps of the tree from the calls `AddCommand`. · uses 1, used by 0

### Row 2

- [module `ikarita-reader-go::patterns::cobra::collect`](cobra/collect.md) · What the pattern `cobra-command` reads in a Go package (05c, "cobra commands", steps 1 to 4): the command literals, where each is bound, the constructors, and the calls `AddCommand`. · uses 3, used by 1
- [module `ikarita-reader-go::patterns::cobra::literal`](cobra/literal.md) · The command literals of the pattern `cobra-command` (05c, "cobra commands", steps 1 and 2): a composite literal of the type `cobra.Command`, its name and its `Run`, and a constructor. · uses 1, used by 1
