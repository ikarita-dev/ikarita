---
type: Part
title: "module ikarita-reader-go::patterns"
description: "The entry-point patterns of the Go reader (03c, 05c): each pattern is one small unit with its own example (D79)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::patterns`

# module `ikarita-reader-go::patterns`

- Kind: module
- Code: [`crates/reader-go/src/patterns.rs`](../../../../crates/reader-go/src/patterns.rs)

## What it does

> The entry-point patterns of the Go reader (03c, 05c): each pattern is
> one small unit with its own example (D79). The unit is one Go package:
> its built files that parse and have the name of the package. The owner
> of each entry point is the Go package.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-go/src/patterns.rs:14`](../../../../crates/reader-go/src/patterns.rs#L14)
- [module `ikarita-reader-go::literal`](literal.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/patterns/node.rs:8`](../../../../crates/reader-go/src/patterns/node.rs#L8)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/patterns.rs:16`](../../../../crates/reader-go/src/patterns.rs#L16)
- [module `ikarita-reader-go::tags`](tags.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/patterns/chi.rs:13`](../../../../crates/reader-go/src/patterns/chi.rs#L13)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](entries.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-go/src/entries.rs:13`](../../../../crates/reader-go/src/entries.rs#L13)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/package.rs:11`](../../../../crates/reader-go/src/package.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]
  crate__ikarita_reader_go__literal["module literal"]
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__parse["module parse"]
  crate__ikarita_reader_go__patterns["module patterns"]:::this
  crate__ikarita_reader_go__tags["module tags"]
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__patterns -.-> crate__ikarita_model
  crate__ikarita_reader_go__patterns -.-> crate__ikarita_reader_go__literal
  crate__ikarita_reader_go__patterns -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns -.-> crate__ikarita_reader_go__tags
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 5 parts inside, 5 related parts outside and 15 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]:::outside
  crate__ikarita_reader_go__literal["module literal"]:::outside
  crate__ikarita_reader_go__parse["module parse"]:::outside
  crate__ikarita_reader_go__tags["module tags"]:::outside
  subgraph crate__ikarita_reader_go__patterns ["module patterns"]
    crate__ikarita_reader_go__patterns__chi["module chi"]
    crate__ikarita_reader_go__patterns__cobra["module cobra"]
    crate__ikarita_reader_go__patterns__net_Uhttp["module net_http"]
    crate__ikarita_reader_go__patterns__node["module node"]
    crate__ikarita_reader_go__patterns__receiver["module receiver"]
  end
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__patterns__chi
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__patterns__cobra
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__patterns__net_Uhttp
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_model
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_reader_go__patterns__receiver
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_reader_go__tags
  crate__ikarita_reader_go__patterns__cobra -.-> crate__ikarita_model
  crate__ikarita_reader_go__patterns__cobra -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__net_Uhttp -.-> crate__ikarita_model
  crate__ikarita_reader_go__patterns__net_Uhttp -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__net_Uhttp -.-> crate__ikarita_reader_go__patterns__receiver
  crate__ikarita_reader_go__patterns__node -.-> crate__ikarita_reader_go__literal
  crate__ikarita_reader_go__patterns__node -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns__receiver -.-> crate__ikarita_reader_go__patterns__node
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::patterns::chi`](patterns/chi.md) · The pattern `chi-route` (05c, "chi routes"): the route methods of a chi router that the receiver rule knows, with the prefixes of the `Route` and `Mount` calls around them in the syntax tree. · uses 4, used by 1
- [module `ikarita-reader-go::patterns::cobra`](patterns/cobra.md) · The pattern `cobra-command` (05c, "cobra commands", steps 5 to 7): the roots of the tree of commands, and a walk from each root, with a stack of its own. · uses 2, used by 1
- [module `ikarita-reader-go::patterns::net_http`](patterns/net_http.md) · The pattern `net-http-route` (05c, "net/http routes"): the calls `http.HandleFunc`, `http.Handle`, and `<mux>.HandleFunc`, `<mux>.Handle` on a mux that the receiver rule knows. · uses 3, used by 1

### Row 2

- [module `ikarita-reader-go::patterns::node`](patterns/node.md) · What the Go patterns read in a syntax tree of tree-sitter (05c): the text and the line of a node, a string literal, the local name of an import, `<pkg>.X` and `<pkg>.T`, and a walk of the tree with a stack of its own, so that deep code cannot overflow the stack. · uses 2, used by 4
- [module `ikarita-reader-go::patterns::receiver`](patterns/receiver.md) · The receiver rule (05c, "The receiver rule"): the names of a Go package that hold a mux or a router, known by the text only, from a set of types and a set of constructors. · uses 1, used by 2
