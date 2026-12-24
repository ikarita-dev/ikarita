---
type: Part
title: "module ikarita-reader-go::patterns::chi"
description: "The pattern `chi-route` (05c, \"chi routes\"): the route methods of a chi router that the receiver rule knows, with the prefixes of the `Route` and `Mount` calls around them in the syntax tree."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::patterns`](../patterns.md) › module `ikarita-reader-go::patterns::chi`

# module `ikarita-reader-go::patterns::chi`

- Kind: module
- Code: [`crates/reader-go/src/patterns/chi.rs`](../../../../../crates/reader-go/src/patterns/chi.rs)

## What it does

> The pattern `chi-route` (05c, "chi routes"): the route methods of a
> chi router that the receiver rule knows, with the prefixes of the
> `Route` and `Mount` calls around them in the syntax tree.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/chi.rs:7`](../../../../../crates/reader-go/src/patterns/chi.rs#L7)
- [module `ikarita-reader-go::parse`](../parse.md) · approximate · `use` line · [`crates/reader-go/src/patterns/chi.rs:13`](../../../../../crates/reader-go/src/patterns/chi.rs#L13)
- [module `ikarita-reader-go::patterns::node`](node.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/chi.rs:10`](../../../../../crates/reader-go/src/patterns/chi.rs#L10)
- [module `ikarita-reader-go::patterns::receiver`](receiver.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/chi.rs:11`](../../../../../crates/reader-go/src/patterns/chi.rs#L11)
- [module `ikarita-reader-go::tags`](../tags.md) · approximate · `use` line · [`crates/reader-go/src/patterns/chi.rs:14`](../../../../../crates/reader-go/src/patterns/chi.rs#L14)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](../entries.md) · approximate · path in the code · [`crates/reader-go/src/entries.rs:159`](../../../../../crates/reader-go/src/entries.rs#L159)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]:::outside
  crate__ikarita_reader_go__parse["module parse"]:::outside
  crate__ikarita_reader_go__patterns__chi["module chi"]:::this
  crate__ikarita_reader_go__patterns__node["module node"]
  crate__ikarita_reader_go__patterns__receiver["module receiver"]
  crate__ikarita_reader_go__tags["module tags"]:::outside
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__patterns__chi
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_model
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_reader_go__patterns__receiver
  crate__ikarita_reader_go__patterns__chi -.-> crate__ikarita_reader_go__tags
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
