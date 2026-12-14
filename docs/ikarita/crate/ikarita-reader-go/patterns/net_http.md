---
type: Part
title: "module ikarita-reader-go::patterns::net_http"
description: "The pattern `net-http-route` (05c, \"net/http routes\"): the calls `http.HandleFunc`, `http.Handle`, and `<mux>.HandleFunc`, `<mux>.Handle` on a mux that the receiver rule knows."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::patterns`](../patterns.md) › module `ikarita-reader-go::patterns::net_http`

# module `ikarita-reader-go::patterns::net_http`

- Kind: module
- Code: [`crates/reader-go/src/patterns/net_http.rs`](../../../../../crates/reader-go/src/patterns/net_http.rs)

## What it does

> The pattern `net-http-route` (05c, "net/http routes"): the calls
> `http.HandleFunc`, `http.Handle`, and `<mux>.HandleFunc`,
> `<mux>.Handle` on a mux that the receiver rule knows.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/net_http.rs:5`](../../../../../crates/reader-go/src/patterns/net_http.rs#L5)
- [module `ikarita-reader-go::parse`](../parse.md) · approximate · `use` line · [`crates/reader-go/src/patterns/net_http.rs:10`](../../../../../crates/reader-go/src/patterns/net_http.rs#L10)
- [module `ikarita-reader-go::patterns::node`](node.md) · approximate · `use` line · [`crates/reader-go/src/patterns/net_http.rs:7`](../../../../../crates/reader-go/src/patterns/net_http.rs#L7)
- [module `ikarita-reader-go::patterns::receiver`](receiver.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/net_http.rs:8`](../../../../../crates/reader-go/src/patterns/net_http.rs#L8)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](../entries.md) · approximate · path in the code · [`crates/reader-go/src/entries.rs:150`](../../../../../crates/reader-go/src/entries.rs#L150)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]:::outside
  crate__ikarita_reader_go__parse["module parse"]:::outside
  crate__ikarita_reader_go__patterns__net_Uhttp["module net_http"]:::this
  crate__ikarita_reader_go__patterns__node["module node"]
  crate__ikarita_reader_go__patterns__receiver["module receiver"]
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__patterns__net_Uhttp
  crate__ikarita_reader_go__patterns__net_Uhttp -.-> crate__ikarita_model
  crate__ikarita_reader_go__patterns__net_Uhttp -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns__net_Uhttp -.-> crate__ikarita_reader_go__patterns__node
  crate__ikarita_reader_go__patterns__net_Uhttp -.-> crate__ikarita_reader_go__patterns__receiver
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
