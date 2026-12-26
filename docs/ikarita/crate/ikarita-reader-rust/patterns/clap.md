---
type: Part
title: "module ikarita-reader-rust::patterns::clap"
description: "The pattern `clap-command` (04d, \"clap derive commands\"): the commands of the derive style of clap, from each root down its subcommand enums."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::clap`

# module `ikarita-reader-rust::patterns::clap`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/clap.rs`](../../../../../crates/reader-rust/src/patterns/clap.rs)

## What it does

> The pattern `clap-command` (04d, "clap derive commands"): the commands
> of the derive style of clap, from each root down its subcommand enums.
> The walk uses a stack of its own, not recursion.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/patterns/clap.rs:10`](../../../../../crates/reader-rust/src/patterns/clap.rs#L10)
- [module `ikarita-reader-rust::patterns::syntax`](syntax.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/patterns/clap/collect.rs:14`](../../../../../crates/reader-rust/src/patterns/clap/collect.rs#L14)
- [module `ikarita-reader-rust::source`](../source.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/patterns/clap/collect.rs:16`](../../../../../crates/reader-rust/src/patterns/clap/collect.rs#L16)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-rust::entries`](../entries.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/entries.rs:103`](../../../../../crates/reader-rust/src/entries.rs#L103)
- [module `ikarita-reader-rust::patterns::summary`](summary.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/summary.rs:9`](../../../../../crates/reader-rust/src/patterns/summary.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__entries["module entries"]:::outside
  crate__ikarita_reader_rust__patterns__clap["module clap"]:::this
  crate__ikarita_reader_rust__patterns__summary["module summary"]
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__patterns__clap
  crate__ikarita_reader_rust__patterns__clap -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__clap -.-> crate__ikarita_reader_rust__patterns__syntax
  crate__ikarita_reader_rust__patterns__clap -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__patterns__summary -.-> crate__ikarita_reader_rust__patterns__clap
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 4 related parts outside and 10 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__entries["module entries"]:::outside
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]:::outside
  crate__ikarita_reader_rust__source["module source"]:::outside
  subgraph crate__ikarita_reader_rust__patterns__clap ["module clap"]
    crate__ikarita_reader_rust__patterns__clap__case["module case"]
    crate__ikarita_reader_rust__patterns__clap__collect["module collect"]
    crate__ikarita_reader_rust__patterns__clap__fields["module fields"]
    crate__ikarita_reader_rust__patterns__clap__walk["module walk"]
  end
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__patterns__clap__walk
  crate__ikarita_reader_rust__patterns__clap__collect -.-> crate__ikarita_reader_rust__patterns__clap__fields
  crate__ikarita_reader_rust__patterns__clap__collect -.-> crate__ikarita_reader_rust__patterns__syntax
  crate__ikarita_reader_rust__patterns__clap__collect -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__patterns__clap__fields -.-> crate__ikarita_reader_rust__patterns__clap__collect
  crate__ikarita_reader_rust__patterns__clap__fields -.-> crate__ikarita_reader_rust__patterns__syntax
  crate__ikarita_reader_rust__patterns__clap__fields -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__patterns__clap__walk -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__clap__walk -.-> crate__ikarita_reader_rust__patterns__clap__case
  crate__ikarita_reader_rust__patterns__clap__walk -.-> crate__ikarita_reader_rust__patterns__clap__collect
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::patterns::clap::walk`](clap/walk.md) · The walk of the pattern `clap-command` (04d, steps 4 to 8): from each root down its subcommand enums, with a stack of its own. · uses 3, used by 1

### Row 2

- [module `ikarita-reader-rust::patterns::clap::case`](clap/case.md) · The name of a clap variant in the case of `rename_all` (04d, step 5): exactly the result of the `heck` crate 0.5, as `clap_derive` uses it. · uses 0, used by 1
- [module `ikarita-reader-rust::patterns::clap::collect`](clap/collect.md) · What the pattern `clap-command` reads in a crate (04d, "clap derive commands"): each struct and each enum, with the attributes `#[command(...)]` and `#[clap(...)]` read in the same way. · uses 3, used by 2
- [module `ikarita-reader-rust::patterns::clap::fields`](clap/fields.md) · The fields and the variants of the structs and enums that the pattern `clap-command` reads (04d, steps 3 to 6): the subcommand field, the last name of a type, the kind of a variant, and the line of each. · uses 3, used by 1
