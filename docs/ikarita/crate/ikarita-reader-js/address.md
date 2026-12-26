---
type: Part
title: "module ikarita-reader-js::address"
description: "The addresses and the path calls of one file (22a, 22c): the walk of `parse` gives each node to `Collector::node`, which keeps the strings, the calls and the bindings of the file; `finish` finds the head of each argument of a request call (the request rule, D305) and gives the facts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::address`

# module `ikarita-reader-js::address`

- Kind: module
- Code: [`crates/reader-js/src/address.rs`](../../../../crates/reader-js/src/address.rs)

## What it does

> The addresses and the path calls of one file (22a, 22c): the walk of
> `parse` gives each node to `Collector::node`, which keeps the strings,
> the calls and the bindings of the file; `finish` finds the head of each
> argument of a request call (the request rule, D305) and gives the
> facts. Only the host of an address is kept, and only the literal start
> of a path.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/address.rs:10`](../../../../crates/reader-js/src/address.rs#L10)
- [module `ikarita-reader-js::env`](env.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/address/head.rs:96`](../../../../crates/reader-js/src/address/head.rs#L96)
- [module `ikarita-reader-js::literal`](literal.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/address/head.rs:139`](../../../../crates/reader-js/src/address/head.rs#L139)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-js/src/address.rs:14`](../../../../crates/reader-js/src/address.rs#L14)

Indirect: 38 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse.rs:9`](../../../../crates/reader-js/src/parse.rs#L9)
- [module `ikarita-reader-js::read_calls`](read_calls.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-js/src/read_calls.rs:11`](../../../../crates/reader-js/src/read_calls.rs#L11)
- [module `ikarita-reader-js::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/calls.rs:12`](../../../../crates/reader-js/src/request/calls.rs#L12)

Indirect: 25 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__address["module address"]:::this
  crate__ikarita_reader_js__env["module env"]
  crate__ikarita_reader_js__literal["module literal"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__read_Ucalls["module read_calls"]
  crate__ikarita_reader_js__request["module request"]
  crate__ikarita_reader_js__address -.-> crate__ikarita_model
  crate__ikarita_reader_js__address -.-> crate__ikarita_reader_js__env
  crate__ikarita_reader_js__address -.-> crate__ikarita_reader_js__literal
  crate__ikarita_reader_js__address -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__address
  crate__ikarita_reader_js__read_Ucalls -.-> crate__ikarita_reader_js__address
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__address
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 4 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__env["module env"]:::outside
  crate__ikarita_reader_js__literal["module literal"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  subgraph crate__ikarita_reader_js__address ["module address"]
    crate__ikarita_reader_js__address__head["module head"]
    crate__ikarita_reader_js__address__route["module route"]
  end
  crate__ikarita_reader_js__address__head -.-> crate__ikarita_reader_js__env
  crate__ikarita_reader_js__address__head -.-> crate__ikarita_reader_js__literal
  crate__ikarita_reader_js__address__head -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__address__route -.-> crate__ikarita_model
  crate__ikarita_reader_js__address__route -.-> crate__ikarita_reader_js__parse
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::address::head`](address/head.md) · The head of an expression (22a, "The request rule"): its address at the start, through templates, `+`, default values, calls and the bindings of the same file, at most 4 names. · uses 3, used by 0
- [module `ikarita-reader-js::address::route`](address/route.md) · The calls of a file that can reach a route of its own App: the whole path with a hole for each part that only the run gives, and the small functions of the App that pass a path on to a request. · uses 2, used by 0
