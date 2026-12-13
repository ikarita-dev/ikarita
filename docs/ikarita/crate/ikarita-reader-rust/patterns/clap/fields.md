---
type: Part
title: "module ikarita-reader-rust::patterns::clap::fields"
description: "The fields and the variants of the structs and enums that the pattern `clap-command` reads (04d, steps 3 to 6): the subcommand field, the last name of a type, the kind of a variant, and the line of each."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../../patterns.md) › [module `ikarita-reader-rust::patterns::clap`](../clap.md) › module `ikarita-reader-rust::patterns::clap::fields`

# module `ikarita-reader-rust::patterns::clap::fields`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/clap/fields.rs`](../../../../../../crates/reader-rust/src/patterns/clap/fields.rs)

## What it does

> The fields and the variants of the structs and enums that the pattern
> `clap-command` reads (04d, steps 3 to 6): the subcommand field, the
> last name of a type, the kind of a variant, and the line of each.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::patterns::clap::collect`](collect.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/clap/fields.rs:8`](../../../../../../crates/reader-rust/src/patterns/clap/fields.rs#L8)
- [module `ikarita-reader-rust::patterns::syntax`](../syntax.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/clap/fields.rs:9`](../../../../../../crates/reader-rust/src/patterns/clap/fields.rs#L9)
- [module `ikarita-reader-rust::source`](../../source.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/clap/fields.rs:10`](../../../../../../crates/reader-rust/src/patterns/clap/fields.rs#L10)

## Used by

- [module `ikarita-reader-rust::patterns::clap::collect`](collect.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/clap/collect.rs:11`](../../../../../../crates/reader-rust/src/patterns/clap/collect.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__patterns__clap__collect["module collect"]
  crate__ikarita_reader_rust__patterns__clap__fields["module fields"]:::this
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]:::outside
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__patterns__clap__collect -.-> crate__ikarita_reader_rust__patterns__clap__fields
  crate__ikarita_reader_rust__patterns__clap__fields -.-> crate__ikarita_reader_rust__patterns__clap__collect
  crate__ikarita_reader_rust__patterns__clap__fields -.-> crate__ikarita_reader_rust__patterns__syntax
  crate__ikarita_reader_rust__patterns__clap__fields -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
