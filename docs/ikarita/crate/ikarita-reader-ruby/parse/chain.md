---
type: Part
title: "module ikarita-reader-ruby::parse::chain"
description: "One chain of calls (33h): `Repair.finished.find(id)` has the root `Repair` and the calls `finished` and `find`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::chain`

# module `ikarita-reader-ruby::parse::chain`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/chain.rs`](../../../../../crates/reader-ruby/src/parse/chain.rs)

## What it does

> One chain of calls (33h): `Repair.finished.find(id)` has the root
> `Repair` and the calls `finished` and `find`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::parse::constant`](constant.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/chain.rs:7`](../../../../../crates/reader-ruby/src/parse/chain.rs#L7)

## Used by

- [module `ikarita-reader-ruby::parse::inside`](inside.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-ruby/src/parse/inside.rs:10`](../../../../../crates/reader-ruby/src/parse/inside.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__parse__chain["module chain"]:::this
  crate__ikarita_reader_ruby__parse__constant["module constant"]
  crate__ikarita_reader_ruby__parse__inside["module inside"]
  crate__ikarita_reader_ruby__parse__chain -.-> crate__ikarita_reader_ruby__parse__constant
  crate__ikarita_reader_ruby__parse__inside -.-> crate__ikarita_reader_ruby__parse__chain
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_ruby__parse__chain ["module chain"]
    crate__ikarita_reader_ruby__parse__chain__record["module record"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::parse::chain::record`](chain/record.md) · What the code around a `save` says of the record (33h): the one in `unless new_record?` is in the database, so no callback of a new record runs. · uses 0, used by 0
