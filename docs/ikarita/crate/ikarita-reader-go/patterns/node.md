---
type: Part
title: "module ikarita-reader-go::patterns::node"
description: "What the Go patterns read in a syntax tree of tree-sitter (05c): the text and the line of a node, a string literal, the local name of an import, `<pkg>.X` and `<pkg>.T`, and a walk of the tree with a stack of its own, so that deep code cannot overflow the stack."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::patterns`](../patterns.md) › module `ikarita-reader-go::patterns::node`

# module `ikarita-reader-go::patterns::node`

- Kind: module
- Code: [`crates/reader-go/src/patterns/node.rs`](../../../../../crates/reader-go/src/patterns/node.rs)

## What it does

> What the Go patterns read in a syntax tree of tree-sitter (05c): the
> text and the line of a node, a string literal, the local name of an
> import, `<pkg>.X` and `<pkg>.T`, and a walk of the tree with a stack of
> its own, so that deep code cannot overflow the stack.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::literal`](../literal.md) · approximate · `use` line · [`crates/reader-go/src/patterns/node.rs:8`](../../../../../crates/reader-go/src/patterns/node.rs#L8)
- [module `ikarita-reader-go::parse`](../parse.md) · approximate · `use` line · [`crates/reader-go/src/patterns/node.rs:9`](../../../../../crates/reader-go/src/patterns/node.rs#L9)

## Used by

- [module `ikarita-reader-go::patterns::chi`](chi.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/chi.rs:10`](../../../../../crates/reader-go/src/patterns/chi.rs#L10)
- [module `ikarita-reader-go::patterns::cobra`](cobra.md) · approximate · 2 relations of parts inside · [`crates/reader-go/src/patterns/cobra/collect.rs:12`](../../../../../crates/reader-go/src/patterns/cobra/collect.rs#L12)
- [module `ikarita-reader-go::patterns::net_http`](net_http.md) · approximate · `use` line · [`crates/reader-go/src/patterns/net_http.rs:7`](../../../../../crates/reader-go/src/patterns/net_http.rs#L7)
- [module `ikarita-reader-go::patterns::receiver`](receiver.md) · approximate · `use` line · [`crates/reader-go/src/patterns/receiver.rs:11`](../../../../../crates/reader-go/src/patterns/receiver.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__literal["module literal"]:::outside
  crate__ikarita_reader_go__parse["module parse"]:::outside
  crate__ikarita_reader_go__patterns__chi["module chi"]
  crate__ikarita_reader_go__patterns__cobra["module cobra"]
  crate__ikarita_reader_go__patterns__net_Uhttp["module net_http"]
  crate__ikarita_reader_go__patterns__node["module node"]:::this
  crate__ikarita_reader_go__patterns__receiver["module receiver"]
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__cobra -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__net_Uhttp -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__node -.-> crate__ikarita_reader_go__literal
  crate__ikarita_reader_go__patterns__node -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns__receiver -.-> crate__ikarita_reader_go__patterns__node
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
