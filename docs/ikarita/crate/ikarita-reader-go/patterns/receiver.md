---
type: Part
title: "module ikarita-reader-go::patterns::receiver"
description: "The receiver rule (05c, \"The receiver rule\"): the names of a Go package that hold a mux or a router, known by the text only, from a set of types and a set of constructors."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::patterns`](../patterns.md) › module `ikarita-reader-go::patterns::receiver`

# module `ikarita-reader-go::patterns::receiver`

- Kind: module
- Code: [`crates/reader-go/src/patterns/receiver.rs`](../../../../../crates/reader-go/src/patterns/receiver.rs)

## What it does

> The receiver rule (05c, "The receiver rule"): the names of a Go package
> that hold a mux or a router, known by the text only, from a set of
> types and a set of constructors. The names are collected for the whole
> unit: a summary of each file, then one resolution.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::parse`](../parse.md) · approximate · `use` line · [`crates/reader-go/src/patterns/receiver.rs:10`](../../../../../crates/reader-go/src/patterns/receiver.rs#L10)
- [module `ikarita-reader-go::patterns::node`](node.md) · approximate · `use` line · [`crates/reader-go/src/patterns/receiver.rs:12`](../../../../../crates/reader-go/src/patterns/receiver.rs#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-go::patterns::chi`](chi.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/chi.rs:11`](../../../../../crates/reader-go/src/patterns/chi.rs#L11)
- [module `ikarita-reader-go::patterns::net_http`](net_http.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/net_http.rs:8`](../../../../../crates/reader-go/src/patterns/net_http.rs#L8)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__parse["module parse"]:::outside
  crate__ikarita_reader_go__patterns__chi["module chi"]
  crate__ikarita_reader_go__patterns__net_Uhttp["module net_http"]
  crate__ikarita_reader_go__patterns__node["module node"]
  crate__ikarita_reader_go__patterns__receiver["module receiver"]:::this
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_reader_go__patterns__receiver
  crate__ikarita_reader_go__patterns__net_Uhttp -.-> crate__ikarita_reader_go__patterns__receiver
  crate__ikarita_reader_go__patterns__receiver -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns__receiver -.-> crate__ikarita_reader_go__patterns__node
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
